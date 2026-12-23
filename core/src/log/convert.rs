use std::io::Write;
use std::path::{Path, PathBuf};

use super::{normalize, Frame, ParsedLog};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConvertFormat {
    Asc,
    Blf,
    Csv,
}

impl ConvertFormat {
    pub fn from_ext(path: &Path) -> Option<Self> {
        match path
            .extension()
            .map(|s| s.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default()
            .as_str()
        {
            "asc" => Some(Self::Asc),
            "blf" => Some(Self::Blf),
            "csv" => Some(Self::Csv),
            _ => None,
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "asc" => Some(Self::Asc),
            "blf" => Some(Self::Blf),
            "csv" => Some(Self::Csv),
            _ => None,
        }
    }

    pub fn ext(self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Blf => "blf",
            Self::Csv => "csv",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Asc => "ASC",
            Self::Blf => "BLF",
            Self::Csv => "CSV",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ConvertReport {
    pub input: PathBuf,
    pub output: PathBuf,
    pub input_format: String,
    pub output_format: ConvertFormat,
    pub input_frames: usize,
    pub output_frames: usize,
    pub skipped_eth: usize,
    pub warnings: Vec<String>,
}

impl ConvertReport {
    pub fn summary(&self) -> String {
        let mut s = format!(
            "转换完成：{} → {}，输入 {} 帧，输出 {} 帧",
            self.input_format,
            self.output_format.label(),
            self.input_frames,
            self.output_frames
        );
        if self.skipped_eth > 0 {
            s.push_str(&format!("，跳过以太网帧 {} 帧", self.skipped_eth));
        }
        if let Some(first) = self.warnings.first() {
            s.push_str(&format!("（{}）", first));
        }
        s
    }
}

pub fn convert_file(
    input: &Path,
    output: &Path,
    fmt: ConvertFormat,
) -> Result<ConvertReport, String> {
    let ext = input
        .extension()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if matches!(ext.as_str(), "pcap" | "pcapng" | "cap") {
        return Err("PCAP/PCAPNG 是以太网抓包，不支持转为 ASC/BLF/CSV".into());
    }
    let parsed = super::parse_file(input)?;
    let mut log = normalize(parsed);
    let input_format = log.format.to_string();
    let input_frames = log.frames.len();
    let mut warnings = std::mem::take(&mut log.warnings);
    if warnings.len() > 20 {
        warnings.truncate(20);
    }
    if log
        .frames
        .iter()
        .any(|f| !matches!(f, Frame::Can(_) | Frame::Error(_)))
    {
        warnings.push("以太网帧不在 CAN 域转换范围内，将跳过并计数".into());
    }
    let (output_frames, skipped_eth) = match fmt {
        ConvertFormat::Asc => {
            let text = build_asc(&log);
            if let Some(parent) = output.parent() {
                if !parent.as_os_str().is_empty() && !parent.exists() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("创建输出目录失败: {e}"))?;
                }
            }
            std::fs::write(output, text.as_bytes())
                .map_err(|e| format!("写入 ASC 失败: {e}"))?;
            count_written(&log)
        }
        ConvertFormat::Blf => {
            let bytes = build_blf(&log)?;
            if let Some(parent) = output.parent() {
                if !parent.as_os_str().is_empty() && !parent.exists() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("创建输出目录失败: {e}"))?;
                }
            }
            std::fs::write(output, &bytes).map_err(|e| format!("写入 BLF 失败: {e}"))?;
            count_written(&log)
        }
        ConvertFormat::Csv => {
            let (lines, written, skipped) = super::csv::write_frames(&log.frames, log.base_unix);
            if let Some(parent) = output.parent() {
                if !parent.as_os_str().is_empty() && !parent.exists() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("创建输出目录失败: {e}"))?;
                }
            }
            let text = lines.join("\n") + "\n";
            std::fs::write(output, text.as_bytes())
                .map_err(|e| format!("写入 CSV 失败: {e}"))?;
            (written, skipped)
        }
    };
    Ok(ConvertReport {
        input: input.to_path_buf(),
        output: output.to_path_buf(),
        input_format,
        output_format: fmt,
        input_frames,
        output_frames,
        skipped_eth,
        warnings,
    })
}

fn count_written(log: &ParsedLog) -> (usize, usize) {
    let mut written = 0;
    let mut skipped = 0;
    for f in &log.frames {
        match f {
            Frame::Can(_) | Frame::Error(_) => written += 1,
            Frame::Eth(_) => skipped += 1,
        }
    }
    (written, skipped)
}

fn frame_ref_any(log: &ParsedLog) -> f64 {
    let mut lo = f64::INFINITY;
    for f in &log.frames {
        let t = f.ts();
        if t < lo {
            lo = t;
        }
    }
    if lo.is_finite() {
        lo
    } else {
        0.0
    }
}

fn build_asc(log: &ParsedLog) -> String {
    let t_ref = frame_ref_any(log);
    let abs_base = match log.base_unix {
        Some(b) if b.abs() > 1.0e8 => Some(b + t_ref),
        _ => None,
    };
    let mut out = String::new();
    let mut has_fd = false;
    for f in &log.frames {
        if let Frame::Can(c) = f {
            if c.fd {
                has_fd = true;
            }
        }
    }
    if let Some(abs) = abs_base {
        out.push_str(&format!("date {}\n", format_asc_date(abs)));
    }
    out.push_str(if abs_base.is_some() {
        "base hex  timestamps absolute\n"
    } else {
        "base hex  timestamps relative\n"
    });
    out.push_str("internal events logged\n");
    out.push_str("// version 10.0.0\n");
    if let Some(abs) = abs_base {
        out.push_str(&format!("Begin Triggerblock {}\n", format_asc_date(abs)));
    } else {
        out.push_str("Begin Triggerblock\n");
    }
    out.push_str(&format!("{:9.6} Start of measurement\n", 0.0));
    let _ = has_fd;
    for f in &log.frames {
        let t = (f.ts() - t_ref).max(0.0);
        match f {
            Frame::Can(c) => {
                let dir = match c.dir_tx {
                    Some(true) => "Tx",
                    Some(false) => "Rx",
                    None => "Rx",
                };
                let id_tok = if c.extended {
                    format!("{:X}x", c.id)
                } else {
                    format!("{:X}", c.id)
                };
                if c.fd {
                    let dlc = len_to_dlc_code(c.data.len());
                    let mut line = format!(
                        "{:9.6} CANFD {:>3} {:<3} {:>8} {} 0 {:X} {}",
                        t,
                        c.channel,
                        dir,
                        id_tok,
                        if c.brs { 1 } else { 0 },
                        dlc,
                        c.data.len()
                    );
                    for b in &c.data {
                        line.push_str(&format!(" {:02X}", b));
                    }
                    out.push_str(&line);
                    out.push('\n');
                } else {
                    let mut line = if c.remote {
                        format!(
                            "{:9.6} {:>3} {:<15} {:<4} r {:X}",
                            t,
                            c.channel,
                            id_tok,
                            dir,
                            c.data.len().min(8)
                        )
                    } else {
                        format!(
                            "{:9.6} {:>3} {:<15} {:<4} d {:X}",
                            t,
                            c.channel,
                            id_tok,
                            dir,
                            c.data.len().min(8)
                        )
                    };
                    for b in c.data.iter().take(8) {
                        line.push_str(&format!(" {:02X}", b));
                    }
                    out.push_str(&line);
                    out.push('\n');
                }
            }
            Frame::Error(e) => {
                let text = e.text.replace(['\r', '\n'], " ");
                let text = text.trim();
                let text = if text.is_empty() { "ErrorFrame" } else { text };
                let shown = if text.eq_ignore_ascii_case("ErrorFrame") {
                    "ErrorFrame".to_string()
                } else if text.to_ascii_lowercase().starts_with("errorframe") {
                    text.to_string()
                } else {
                    format!("ErrorFrame {text}")
                };
                out.push_str(&format!("{:9.6} {:>3} {}\n", t, e.channel, shown));
            }
            Frame::Eth(_) => {}
        }
    }
    out.push_str("End TriggerBlock\n");
    out
}

fn format_asc_date(unix: f64) -> String {
    let (y, mo, d, h, mi, s, _ms, wd) = unix_parts(unix);
    const WD: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MO: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{} {} {:02} {:02}:{:02}:{:02} {:04}",
        WD[(wd % 7) as usize],
        MO[(mo.max(1) - 1) as usize % 12],
        d,
        h,
        mi,
        s,
        y
    )
}

fn unix_parts(unix: f64) -> (i32, u32, u32, u32, u32, u32, u32, u32) {
    let total_ms = (unix * 1000.0).round() as i64;
    let secs = total_ms.div_euclid(1000);
    let ms = total_ms.rem_euclid(1000) as u32;
    let days = secs.div_euclid(86400);
    let sod = secs.rem_euclid(86400);
    let h = (sod / 3600) as u32;
    let mi = ((sod % 3600) / 60) as u32;
    let s = (sod % 60) as u32;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    if mo <= 2 {
        y += 1;
    }
    let wd = (days + 4).rem_euclid(7) as u32;
    (y as i32, mo, d, h, mi, s, ms, wd)
}

fn len_to_dlc_code(len: usize) -> u8 {
    match len {
        0..=8 => len as u8,
        9..=12 => 9,
        13..=16 => 10,
        17..=20 => 11,
        21..=24 => 12,
        25..=32 => 13,
        33..=48 => 14,
        _ => 15,
    }
}

fn build_blf(log: &ParsedLog) -> Result<Vec<u8>, String> {
    let frames: Vec<&Frame> = log
        .frames
        .iter()
        .filter(|f| matches!(f, Frame::Can(_) | Frame::Error(_)))
        .collect();
    let t_ref = frames
        .iter()
        .map(|f| f.ts())
        .fold(f64::INFINITY, f64::min);
    let t_ref = if t_ref.is_finite() { t_ref } else { 0.0 };
    let start_unix = match log.base_unix {
        Some(b) if b.abs() > 1.0e8 => Some(b + t_ref),
        _ => None,
    };
    let mut stop_unix = start_unix;
    let mut inner_objs: Vec<Vec<u8>> = Vec::with_capacity(frames.len());
    for f in &frames {
        let t = (f.ts() - t_ref).max(0.0);
        let raw_ts = (t * 1.0e9).round().max(0.0) as u64;
        let (obj_type, payload) = match f {
            Frame::Can(c) => {
                if c.fd {
                    let mut p = vec![0u8; 84];
                    p[0..2].copy_from_slice(&(c.channel as u16).to_le_bytes());
                    let mut flags = 0u8;
                    if c.remote {
                        flags |= 0x80;
                    }
                    if c.dir_tx == Some(true) {
                        flags |= 0x01;
                    }
                    p[2] = flags;
                    p[3] = len_to_dlc_code(c.data.len());
                    let mut raw_id = c.id & 0x1FFF_FFFF;
                    if c.extended {
                        raw_id |= 0x8000_0000;
                    }
                    p[4..8].copy_from_slice(&raw_id.to_le_bytes());
                    p[8..12].copy_from_slice(&0u32.to_le_bytes());
                    p[12] = 0;
                    let mut fd_flags = 0x01u8;
                    if c.brs {
                        fd_flags |= 0x02;
                    }
                    p[13] = fd_flags;
                    let n = c.data.len().min(64);
                    p[14] = n as u8;
                    let m = n.min(64);
                    p[20..20 + m].copy_from_slice(&c.data[..m]);
                    (100u32, p)
                } else {
                    let mut p = vec![0u8; 16];
                    p[0..2].copy_from_slice(&(c.channel as u16).to_le_bytes());
                    let mut flags = 0u8;
                    if c.remote {
                        flags |= 0x80;
                    }
                    if c.dir_tx == Some(true) {
                        flags |= 0x01;
                    }
                    p[2] = flags;
                    let n = c.data.len().min(8);
                    p[3] = n as u8;
                    let mut raw_id = c.id & 0x1FFF_FFFF;
                    if c.extended {
                        raw_id |= 0x8000_0000;
                    }
                    p[4..8].copy_from_slice(&raw_id.to_le_bytes());
                    p[8..8 + n].copy_from_slice(&c.data[..n]);
                    (1u32, p)
                }
            }
            Frame::Error(e) => {
                let mut p = vec![0u8; 32];
                p[0..2].copy_from_slice(&(e.channel as u16).to_le_bytes());
                (73u32, p)
            }
            Frame::Eth(_) => continue,
        };
        inner_objs.push(make_blf_object(obj_type, &payload, raw_ts));
        if let Some(st) = start_unix {
            let cur = st + t;
            stop_unix = Some(match stop_unix {
                Some(prev) => prev.max(cur),
                None => cur,
            });
        }
    }
    let mut containers: Vec<u8> = Vec::new();
    let mut chunk: Vec<u8> = Vec::new();
    let mut chunk_objs = 0usize;
    let mut containers_uncompressed = 0usize;
    let mut object_count = 0usize;
    const MAX_CONTAINER: usize = 128 * 1024;
    let flush = |chunk: &mut Vec<u8>,
                     containers: &mut Vec<u8>,
                     containers_uncompressed: &mut usize|
     -> Result<(), String> {
        if chunk.is_empty() {
            return Ok(());
        }
        let plain = std::mem::take(chunk);
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(&plain)
            .map_err(|e| format!("压缩 BLF 失败: {e}"))?;
        let compressed = enc
            .finish()
            .map_err(|e| format!("压缩 BLF 失败: {e}"))?;
        let mut body = vec![0u8; 16];
        body[0..2].copy_from_slice(&2u16.to_le_bytes());
        body[8..12].copy_from_slice(&(plain.len() as u32).to_le_bytes());
        body.extend_from_slice(&compressed);
        let obj_size = 16 + body.len();
        let mut obj = Vec::with_capacity(obj_size + (obj_size % 4));
        obj.extend_from_slice(b"LOBJ");
        obj.extend_from_slice(&16u16.to_le_bytes());
        obj.extend_from_slice(&1u16.to_le_bytes());
        obj.extend_from_slice(&(obj_size as u32).to_le_bytes());
        obj.extend_from_slice(&10u32.to_le_bytes());
        obj.extend_from_slice(&body);
        let pad = obj_size % 4;
        obj.extend(std::iter::repeat(0u8).take(pad));
        containers.extend_from_slice(&obj);
        *containers_uncompressed += 16 + 16 + plain.len();
        Ok(())
    };
    let mut chunk_size = 0usize;
    for obj in &inner_objs {
        if !chunk.is_empty() && (chunk_size + obj.len() > MAX_CONTAINER || chunk_objs >= 2500) {
            flush(&mut chunk, &mut containers, &mut containers_uncompressed)?;
            chunk_size = 0;
            chunk_objs = 0;
        }
        chunk.extend_from_slice(obj);
        chunk_size += obj.len();
        chunk_objs += 1;
        object_count += 1;
    }
    flush(&mut chunk, &mut containers, &mut containers_uncompressed)?;

    let zero_time = [0u16; 8];
    let start_st = start_unix.map(system_time_parts).unwrap_or(zero_time);
    let stop_st = stop_unix.map(system_time_parts).unwrap_or(zero_time);
    let mut header = Vec::with_capacity(144);
    header.extend_from_slice(b"LOGG");
    header.extend_from_slice(&144u32.to_le_bytes());
    header.extend_from_slice(&[5, 0, 0, 0, 2, 6, 8, 1]);
    let file_size = (144 + containers.len()) as u64;
    header.extend_from_slice(&file_size.to_le_bytes());
    header.extend_from_slice(&(containers_uncompressed as u64).to_le_bytes());
    header.extend_from_slice(&(object_count as u32).to_le_bytes());
    header.extend_from_slice(&0u32.to_le_bytes());
    for v in start_st {
        header.extend_from_slice(&v.to_le_bytes());
    }
    for v in stop_st {
        header.extend_from_slice(&v.to_le_bytes());
    }
    header.resize(144, 0);
    header.extend_from_slice(&containers);
    Ok(header)
}

fn system_time_parts(unix: f64) -> [u16; 8] {
    if !(unix.is_finite() && unix > 631152000.0) {
        return [0u16; 8];
    }
    let (y, mo, d, h, mi, s, ms, wd) = unix_parts(unix);
    [
        y as u16, mo as u16, wd as u16, d as u16, h as u16, mi as u16, s as u16, ms as u16,
    ]
}

fn make_blf_object(obj_type: u32, payload: &[u8], raw_ts: u64) -> Vec<u8> {
    let obj_size = (32 + payload.len()) as u32;
    let mut obj = Vec::with_capacity(obj_size as usize + (obj_size as usize % 4));
    obj.extend_from_slice(b"LOBJ");
    obj.extend_from_slice(&32u16.to_le_bytes());
    obj.extend_from_slice(&1u16.to_le_bytes());
    obj.extend_from_slice(&obj_size.to_le_bytes());
    obj.extend_from_slice(&obj_type.to_le_bytes());
    obj.extend_from_slice(&2u32.to_le_bytes());
    obj.extend_from_slice(&0u16.to_le_bytes());
    obj.extend_from_slice(&0u16.to_le_bytes());
    obj.extend_from_slice(&raw_ts.to_le_bytes());
    obj.extend_from_slice(payload);
    let pad = obj_size as usize % 4;
    obj.extend(std::iter::repeat(0u8).take(pad));
    obj
}

pub fn convert_with_inferred_format(
    input: &Path,
    output: &Path,
    fmt: Option<ConvertFormat>,
) -> Result<ConvertReport, String> {
    let fmt = match fmt {
        Some(f) => f,
        None => ConvertFormat::from_ext(output).ok_or_else(|| {
            "无法从输出扩展名判断转换格式（请使用 .asc/.blf/.csv 或指定格式）".to_string()
        })?,
    };
    convert_file(input, output, fmt)
}
