use std::path::Path;

use super::{CanData, CanFrame, ErrorFrame, Frame, ParsedLog};

pub fn parse(path: &Path) -> Result<ParsedLog, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("读取 CSV 失败: {e}"))?;
    let text = crate::dbc::decode_text(&bytes);
    let mut lines = text.lines().map(|l| l.trim()).filter(|l| !l.is_empty());
    let header = lines.next().ok_or_else(|| "CSV 文件为空".to_string())?;
    let cols: Vec<String> = split_csv_line(header);
    let find_col = |name: &str| -> Option<usize> {
        cols.iter().position(|c| c.trim().eq_ignore_ascii_case(name))
    };
    let i_time = find_col("Time").ok_or_else(|| "CSV 缺少 Time 列".to_string())?;
    let i_ch = find_col("Channel").ok_or_else(|| "CSV 缺少 Channel 列".to_string())?;
    let i_type = find_col("Type").ok_or_else(|| "CSV 缺少 Type 列".to_string())?;
    let i_dir = find_col("Dir");
    let i_id = find_col("ID");
    let i_ext = find_col("Extended");
    let i_data = find_col("Data");
    let i_brs = find_col("BRS");
    let i_remote = find_col("Remote");
    let i_text = find_col("Text");

    let mut frames: Vec<Frame> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut abs_times: Vec<bool> = Vec::new();
    for (row_no, line) in lines.enumerate() {
        let f = split_csv_line(line);
        let get = |i: Option<usize>| -> &str {
            i.and_then(|idx| f.get(idx)).map(|s| s.as_str()).unwrap_or("")
        };
        let ts: f64 = match get(Some(i_time)).parse() {
            Ok(v) => v,
            Err(_) => {
                if warnings.len() < 20 {
                    warnings.push(format!("CSV 第 {} 行时间无法解析，已跳过", row_no + 2));
                }
                continue;
            }
        };
        abs_times.push(ts.abs() > 1.0e8);
        let channel: u8 = match get(Some(i_ch)).parse() {
            Ok(v) => v,
            Err(_) => {
                if warnings.len() < 20 {
                    warnings.push(format!("CSV 第 {} 行通道无法解析，已跳过", row_no + 2));
                }
                continue;
            }
        };
        let typ = get(Some(i_type)).trim().to_ascii_uppercase();
        let dir_tx = match get(i_dir).trim().to_ascii_lowercase().as_str() {
            "tx" | "1" | "true" => Some(true),
            "rx" | "0" | "false" => Some(false),
            _ => None,
        };
        let data = parse_hex_bytes(get(i_data));
        match typ.as_str() {
            "CANFD" | "CAN_FD" | "CAN FD" => {
                let id_txt = get(i_id)
                    .trim()
                    .trim_start_matches("0x")
                    .trim_start_matches("0X");
                let id = u32::from_str_radix(id_txt, 16).unwrap_or(0);
                let extended = matches!(
                    get(i_ext).trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes"
                );
                let remote = matches!(
                    get(i_remote).trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes"
                );
                let brs = matches!(
                    get(i_brs).trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes"
                );
                frames.push(Frame::Can(CanFrame {
                    ts,
                    channel,
                    id,
                    extended,
                    fd: true,
                    brs,
                    remote,
                    dir_tx,
                    data: CanData::from_slice(&data),
                }));
            }
            "ERROR" | "ERR" => frames.push(Frame::Error(ErrorFrame {
                ts,
                channel,
                text: {
                    let t = get(i_text).trim();
                    if t.is_empty() {
                        "CSV ErrorFrame".into()
                    } else {
                        t.to_string()
                    }
                },
            })),
            "ETH" => {
                if warnings.len() < 20 {
                    warnings.push(format!("CSV 第 {} 行是以太网帧，转换/分析按跳过处理", row_no + 2));
                }
            }
            _ => {
                let id_txt = get(i_id)
                    .trim()
                    .trim_start_matches("0x")
                    .trim_start_matches("0X");
                let id = u32::from_str_radix(id_txt, 16).unwrap_or(0);
                let extended = matches!(
                    get(i_ext).trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes"
                );
                let remote = matches!(
                    get(i_remote).trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes"
                );
                frames.push(Frame::Can(CanFrame {
                    ts,
                    channel,
                    id,
                    extended,
                    fd: false,
                    brs: false,
                    remote,
                    dir_tx,
                    data: CanData::from_slice(&data),
                }));
            }
        }
    }
    let has_abs = !abs_times.is_empty() && abs_times.iter().all(|b| *b);
    Ok(ParsedLog {
        frames,
        warnings,
        format: "CSV",
        base_unix: if has_abs { Some(0.0) } else { None },
    })
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quote = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quote {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    cur.push('"');
                    chars.next();
                } else {
                    in_quote = false;
                }
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            in_quote = true;
        } else if c == ',' {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    out.push(cur.trim().to_string());
    out
}

fn parse_hex_bytes(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let joined: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    let b = joined.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        if let Ok(v) = u8::from_str_radix(&joined[i..i + 2], 16) {
            out.push(v);
        }
        i += 2;
    }
    out
}

pub fn write_frames(
    frames: &[Frame],
    base_unix: Option<f64>,
) -> (Vec<String>, usize, usize) {
    let mut lines = Vec::with_capacity(frames.len() + 1);
    lines.push(
        "Time,Channel,Type,Dir,ID,Extended,DLC,Data,BRS,Remote,Text".to_string(),
    );
    let mut written = 0usize;
    let mut skipped_eth = 0usize;
    for frame in frames {
        let time = match base_unix {
            Some(b) => b + frame.ts(),
            None => frame.ts(),
        };
        match frame {
            Frame::Can(f) => {
                let dir = match f.dir_tx {
                    Some(true) => "Tx",
                    Some(false) => "Rx",
                    None => "",
                };
                let data = f
                    .data
                    .iter()
                    .map(|b| format!("{b:02X}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                let row = [
                    format!("{time:.6}"),
                    f.channel.to_string(),
                    if f.fd { "CANFD".into() } else { "CAN".into() },
                    dir.to_string(),
                    format!("0x{:X}", f.id),
                    if f.extended { "1".into() } else { "0".into() },
                    f.data.len().to_string(),
                    data,
                    if f.brs { "1".into() } else { "0".into() },
                    if f.remote { "1".into() } else { "0".into() },
                    if f.remote { "Remote".into() } else { String::new() },
                ];
                lines.push(
                    row.iter()
                        .map(|c| csv_escape(c))
                        .collect::<Vec<_>>()
                        .join(","),
                );
                written += 1;
            }
            Frame::Eth(_) => skipped_eth += 1,
            Frame::Error(e) => {
                let row = [
                    format!("{time:.6}"),
                    e.channel.to_string(),
                    "ERROR".into(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    e.text.clone(),
                ];
                lines.push(
                    row.iter()
                        .map(|c| csv_escape(c))
                        .collect::<Vec<_>>()
                        .join(","),
                );
                written += 1;
            }
        }
    }
    (lines, written, skipped_eth)
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}
