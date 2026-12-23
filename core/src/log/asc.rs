use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use super::{dlc_to_len, CanData, CanFrame, ErrorFrame, Frame, ParseProgress, ParsedLog, LOAD_CANCELLED};

pub fn parse(path: &Path) -> Result<ParsedLog, String> {
    parse_with_progress(path, None, None)
}

fn trim_ascii(mut b: &[u8]) -> &[u8] {
    while let Some((&first, rest)) = b.split_first() {
        if first.is_ascii_whitespace() {
            b = rest;
        } else {
            break;
        }
    }
    while let Some((&last, rest)) = b.split_last() {
        if last.is_ascii_whitespace() {
            b = rest;
        } else {
            break;
        }
    }
    b
}

fn starts_with_ic(line: &[u8], prefix: &[u8]) -> bool {
    line.len() >= prefix.len() && line[..prefix.len()].eq_ignore_ascii_case(prefix)
}

fn contains_ic(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && hay.len() >= needle.len()
        && hay.windows(needle.len()).any(|w| w.eq_ignore_ascii_case(needle))
}

pub fn parse_with_progress(
    path: &Path,
    progress: Option<&dyn Fn(ParseProgress)>,
    cancel: Option<&AtomicBool>,
) -> Result<ParsedLog, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("读取 ASC 失败: {e}"))?;
    let total = file.metadata().map(|m| m.len()).unwrap_or(0);
    let mut reader = BufReader::with_capacity(1 << 20, file);
    let mut frames = Vec::new();
    let mut warnings = Vec::new();
    let mut base_hex = true;
    let mut date_unix: Option<f64> = None;
    let mut saw_canfd = false;

    let mut line_buf: Vec<u8> = Vec::with_capacity(256);
    let mut line_no: u64 = 0;
    let mut bytes_read: u64 = 0;
    let mut last_report: u64 = 0;
    let report = |progress: Option<&dyn Fn(ParseProgress)>, read: u64, frames: usize| {
        if let Some(cb) = progress {
            cb(ParseProgress {
                bytes_read: read,
                bytes_total: total,
                frames,
            });
        }
    };

    loop {
        line_buf.clear();
        let n = reader
            .read_until(b'\n', &mut line_buf)
            .map_err(|e| format!("读取 ASC 失败: {e}"))?;
        if n == 0 {
            break;
        }
        bytes_read += n as u64;
        line_no += 1;
        if line_no & 0x3FF == 0 {
            if let Some(c) = cancel {
                if c.load(Ordering::Relaxed) {
                    return Err(LOAD_CANCELLED.to_string());
                }
            }
        }
        if progress.is_some() && bytes_read - last_report >= 4 * 1024 * 1024 {
            last_report = bytes_read;
            report(progress, bytes_read, frames.len());
        }

        let raw = trim_ascii(&line_buf);
        if raw.is_empty() {
            continue;
        }
        if starts_with_ic(raw, b"base ") {
            base_hex = !contains_ic(raw, b"dec");
            continue;
        }
        if starts_with_ic(raw, b"date ") {
            if date_unix.is_none() {
                if let Some(rest) = raw.get(5..).and_then(|r| std::str::from_utf8(r).ok()) {
                    date_unix = parse_asc_date(rest);
                }
            }
            continue;
        }
        if starts_with_ic(raw, b"begin triggerblock")
            || starts_with_ic(raw, b"end triggerblock")
            || starts_with_ic(raw, b"internal events")
            || starts_with_ic(raw, b"no internal events")
            || starts_with_ic(raw, b"start of measurement")
            || starts_with_ic(raw, b"version ")
        {
            continue;
        }

        let Ok(line) = std::str::from_utf8(raw) else {
            continue;
        };
        let mut tokens: [&str; 128] = [""; 128];
        let mut ntoks = 0usize;
        for tok in line.split_ascii_whitespace() {
            if ntoks < tokens.len() {
                tokens[ntoks] = tok;
                ntoks += 1;
            }
        }
        if ntoks < 3 {
            continue;
        }
        let ts = match parse_time(tokens[0]) {
            Some(t) => t,
            None => continue,
        };
        let t1 = tokens[1];
        let parsed = if t1.eq_ignore_ascii_case("CANFD") {
            saw_canfd = true;
            parse_canfd(&tokens[2..ntoks], ts, base_hex)
        } else if let Ok(ch) = t1.parse::<u8>() {
            parse_classic(ch, &tokens[2..ntoks], ts, base_hex)
        } else {
            // statistic / J1939 / other non-frame records
            None
        };

        if let Some(frame) = parsed {
            frames.push(frame);
        } else if !t1.eq_ignore_ascii_case("CANFD") && t1.parse::<u8>().is_err() {
            // ignore non-frame lines silently
        } else if warnings.len() < 20 {
            warnings.push(format!("第 {} 行无法解析，已跳过", line_no));
        }
    }

    if let Some(c) = cancel {
        if c.load(Ordering::Relaxed) {
            return Err(LOAD_CANCELLED.to_string());
        }
    }
    report(progress, bytes_read.max(total), frames.len());

    let format = if saw_canfd { "ASC (CAN FD)" } else { "ASC" };
    Ok(ParsedLog {
        frames,
        warnings,
        format,
        base_unix: date_unix,
    })
}

/// Parse `<weekday> <Mon> <day> <H:M:S> <year>` from an ASC date line.
fn parse_asc_date(rest: &str) -> Option<f64> {
    let toks: Vec<&str> = rest.split_whitespace().collect();
    if toks.len() < 5 {
        return None;
    }
    let month = match toks[1].to_ascii_lowercase().as_str() {
        "jan" => 1,
        "feb" => 2,
        "mar" => 3,
        "apr" => 4,
        "may" => 5,
        "jun" => 6,
        "jul" => 7,
        "aug" => 8,
        "sep" => 9,
        "oct" => 10,
        "nov" => 11,
        "dec" => 12,
        _ => return None,
    };
    let day: u32 = toks[2].parse().ok()?;
    let hms: Vec<&str> = toks[3].split(':').collect();
    if hms.len() < 3 {
        return None;
    }
    let hour: u32 = hms[0].parse().ok()?;
    let min: u32 = hms[1].parse().ok()?;
    let sec: u32 = hms[2].parse().ok()?;
    let year: i32 = toks[4].parse().ok()?;
    Some(super::civil_to_unix(year, month, day, hour, min, sec))
}

fn parse_time(s: &str) -> Option<f64> {
    if !s.contains('.') && !s.contains('e') && !s.contains('E') {
        return None;
    }
    s.parse::<f64>().ok()
}

fn parse_id(tok: &str, base_hex: bool) -> Option<(u32, bool)> {
    let (body, extended) = match tok.strip_suffix(['x', 'X']) {
        Some(rest) => (rest, true),
        None => (tok, false),
    };
    let id = if base_hex {
        u32::from_str_radix(body, 16).ok()?
    } else {
        body.parse::<u32>().ok()?
    };
    Some((id, extended))
}

fn parse_byte(tok: &str, base_hex: bool) -> Option<u8> {
    if base_hex {
        u8::from_str_radix(tok, 16).ok()
    } else {
        tok.parse::<u8>().ok()
    }
}

/// tokens start after channel: <id> <dir> <d|r> <dlc> <data...>
fn parse_classic(channel: u8, tokens: &[&str], ts: f64, base_hex: bool) -> Option<Frame> {
    if tokens.is_empty() {
        return None;
    }
    if tokens[0].eq_ignore_ascii_case("ErrorFrame") {
        return Some(Frame::Error(ErrorFrame {
            ts,
            channel,
            text: tokens.join(" "),
        }));
    }
    if tokens.len() < 3 {
        return None;
    }
    let (id, extended) = parse_id(tokens[0], base_hex)?;
    let is_rx = tokens[1].eq_ignore_ascii_case("Rx");
    let is_tx = tokens[1].eq_ignore_ascii_case("Tx") || tokens[1].eq_ignore_ascii_case("TxRq");
    let dir_tx = if is_tx {
        Some(true)
    } else if is_rx {
        Some(false)
    } else {
        return None;
    };
    let mut idx = 2;
    if tokens[idx].eq_ignore_ascii_case("ErrorFrame") {
        return Some(Frame::Error(ErrorFrame {
            ts,
            channel,
            text: tokens[idx..].join(" "),
        }));
    }
    let remote = if tokens[idx].eq_ignore_ascii_case("r") {
        true
    } else if tokens[idx].eq_ignore_ascii_case("d") {
        false
    } else {
        return None;
    };
    idx += 1;
    let dlc_tok = tokens.get(idx)?;
    let dlc = if base_hex {
        usize::from_str_radix(dlc_tok, 16).ok()?
    } else {
        dlc_tok.parse::<usize>().ok()?
    };
    idx += 1;
    let len = dlc.min(8);
    let mut data = CanData::new();
    if !remote {
        for i in 0..len {
            if let Some(b) = tokens.get(idx + i).and_then(|t| parse_byte(t, base_hex)) {
                data.push(b);
            } else {
                break;
            }
        }
    }
    Some(Frame::Can(CanFrame {
        ts,
        channel,
        id,
        extended,
        fd: false,
        brs: false,
        remote,
        dir_tx,
        data,
    }))
}

/// tokens start after "CANFD": layout is either
///   <chan> <dir> <id> <brs> <esi> <dlc> <data_len> <data...>
/// or CANoe 7 layout
///   <chan> <id> <dir> <brs> <esi> <d|r> <dlc> <data_len> <data...>
fn parse_canfd(tokens: &[&str], ts: f64, base_hex: bool) -> Option<Frame> {
    if tokens.len() < 4 {
        return None;
    }
    let channel: u8 = tokens[0].parse().ok()?;
    let is_dir = |s: &str| {
        s.eq_ignore_ascii_case("Rx") || s.eq_ignore_ascii_case("Tx") || s.eq_ignore_ascii_case("TxRq")
    };
    let (id_tok, dir_tok, rest): (&str, &str, &[&str]) = if is_dir(tokens[1]) {
        (tokens[2], tokens[1], &tokens[3..])
    } else if is_dir(tokens[2]) {
        (tokens[1], tokens[2], &tokens[3..])
    } else {
        return None;
    };
    let (id, extended) = parse_id(id_tok, base_hex)?;
    let dir_tx = !dir_tok.eq_ignore_ascii_case("Rx");

    if rest.is_empty() {
        return None;
    }
    if rest[0].eq_ignore_ascii_case("ErrorFrame") {
        return Some(Frame::Error(ErrorFrame {
            ts,
            channel,
            text: rest.join(" "),
        }));
    }

    // Find the 'd'/'r' marker if present (CANoe 7 layout).
    let mut idx = 0;
    let remote;
    if rest
        .get(idx)
        .map(|s| s.eq_ignore_ascii_case("d") || s.eq_ignore_ascii_case("r"))
        == Some(true)
    {
        remote = rest[idx].eq_ignore_ascii_case("r");
        idx += 1;
        // format: marker dlc data_len data...
        let _dlc = rest.get(idx)?;
        idx += 1;
        let dlen: usize = rest.get(idx)?.parse().ok()?;
        idx += 1;
        let mut data = CanData::new();
        for i in 0..dlen {
            if let Some(b) = rest.get(idx + i).and_then(|t| parse_byte(t, base_hex)) {
                data.push(b);
            }
        }
        return Some(Frame::Can(CanFrame {
            ts,
            channel,
            id,
            extended,
            fd: !remote,
            brs: false,
            remote,
            dir_tx: Some(dir_tx),
            data,
        }));
    }

    // Standard layout: <brs> <esi> <dlc> <data_len> <data...>
    let brs = rest.get(idx).map(|s| *s == "1").unwrap_or(false);
    idx += 1;
    let _esi = rest.get(idx).copied().unwrap_or("0");
    idx += 1;
    let dlc_tok = rest.get(idx)?;
    idx += 1;
    let dlen_tok = rest.get(idx)?;
    idx += 1;

    // Some writers emit <dlc> <data_len> where data_len can be decimal; dlc may be hex or dec.
    let dlen: usize = dlen_tok.parse().ok()?;
    let dlc_val = if base_hex {
        usize::from_str_radix(dlc_tok, 16).unwrap_or(dlen)
    } else {
        dlc_tok.parse().unwrap_or(dlen)
    };
    let expected = dlc_to_len(dlc_val as u8);
    let len = if expected == 0 && dlen > 0 { dlen } else { dlen };

    let mut data = CanData::new();
    for i in 0..len.min(64) {
        if let Some(b) = rest.get(idx + i).and_then(|t| parse_byte(t, base_hex)) {
            data.push(b);
        } else {
            break;
        }
    }

    // Optional trailing flags token: if the byte at data_len+2 position exists, detect FD bit.
    let mut fd = true;
    if let Some(flags_tok) = rest.get(idx + len + 2) {
        if let Ok(flags) = u8::from_str_radix(flags_tok, 16) {
            // ASC_FLAG_FD_FRAME = 0x01 (python-can constant)
            fd = (flags & 0x01) != 0 || len > 8;
        }
    }

    Some(Frame::Can(CanFrame {
        ts,
        channel,
        id,
        extended,
        fd,
        brs: fd && brs,
        remote: false,
        dir_tx: Some(dir_tx),
        data,
    }))
}
