pub mod asc;
pub mod blf;
pub mod convert;
pub mod csv;
pub mod pcap;

use std::path::Path;
use std::sync::atomic::AtomicBool;

pub const LOAD_CANCELLED: &str = "已取消加载";

/// Fixed-capacity CAN/CAN FD payload stored inline to avoid one heap allocation per frame.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CanData {
    len: u8,
    buf: [u8; 64],
}

impl Default for CanData {
    fn default() -> Self {
        Self {
            len: 0,
            buf: [0u8; 64],
        }
    }
}

impl CanData {
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn from_slice(bytes: &[u8]) -> Self {
        let n = bytes.len().min(64);
        let mut buf = [0u8; 64];
        buf[..n].copy_from_slice(&bytes[..n]);
        Self {
            len: n as u8,
            buf,
        }
    }

    #[inline]
    pub fn push(&mut self, b: u8) {
        let n = self.len as usize;
        if n < 64 {
            self.buf[n] = b;
            self.len += 1;
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        &self.buf[..self.len as usize]
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len as usize
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl std::ops::Deref for CanData {
    type Target = [u8];
    #[inline]
    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl std::ops::DerefMut for CanData {
    #[inline]
    fn deref_mut(&mut self) -> &mut [u8] {
        let n = self.len as usize;
        &mut self.buf[..n]
    }
}

impl AsRef<[u8]> for CanData {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl<'a> IntoIterator for &'a CanData {
    type Item = &'a u8;
    type IntoIter = std::slice::Iter<'a, u8>;
    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}

impl From<Vec<u8>> for CanData {
    fn from(v: Vec<u8>) -> Self {
        Self::from_slice(&v)
    }
}

impl From<&[u8]> for CanData {
    fn from(v: &[u8]) -> Self {
        Self::from_slice(v)
    }
}

impl std::fmt::Debug for CanData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.as_slice()).finish()
    }
}

#[derive(Clone, Debug)]
pub struct CanFrame {
    pub ts: f64,
    /// 1-based channel number (same convention as ASC).
    pub channel: u8,
    pub id: u32,
    pub extended: bool,
    pub fd: bool,
    pub brs: bool,
    pub remote: bool,
    pub dir_tx: Option<bool>,
    pub data: CanData,
}

#[derive(Clone, Debug)]
pub struct EthFrame {
    pub ts: f64,
    pub channel: u8,
    /// Raw Ethernet frame bytes, starting at the destination MAC.
    pub bytes: Vec<u8>,
    pub dir_tx: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct ErrorFrame {
    pub ts: f64,
    pub channel: u8,
    pub text: String,
}

#[derive(Clone, Debug)]
pub enum Frame {
    Can(CanFrame),
    Eth(EthFrame),
    Error(ErrorFrame),
}

impl Frame {
    pub fn ts(&self) -> f64 {
        match self {
            Frame::Can(f) => f.ts,
            Frame::Eth(f) => f.ts,
            Frame::Error(f) => f.ts,
        }
    }

    pub fn channel(&self) -> u8 {
        match self {
            Frame::Can(f) => f.channel,
            Frame::Eth(f) => f.channel,
            Frame::Error(f) => f.channel,
        }
    }
}

pub struct ParsedLog {
    pub frames: Vec<Frame>,
    pub warnings: Vec<String>,
    pub format: &'static str,
    /// Unix timestamp corresponding to frame ts = 0 (None when the log has no absolute date).
    pub base_unix: Option<f64>,
}

pub fn civil_to_unix(year: i32, month: u32, day: u32, hour: u32, min: u32, sec: u32) -> f64 {
    let y = if month <= 2 { year - 1 } else { year } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = month as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    days as f64 * 86400.0 + hour as f64 * 3600.0 + min as f64 * 60.0 + sec as f64
}

#[derive(Clone, Copy, Default)]
pub struct ParseProgress {
    pub bytes_read: u64,
    pub bytes_total: u64,
    pub frames: usize,
}

pub fn parse_file(path: &Path) -> Result<ParsedLog, String> {
    parse_file_with_progress(path, None, None)
}

pub fn parse_file_with_progress(
    path: &Path,
    progress: Option<&dyn Fn(ParseProgress)>,
    cancel: Option<&AtomicBool>,
) -> Result<ParsedLog, String> {
    if cancel.map(|c| c.load(std::sync::atomic::Ordering::Relaxed)).unwrap_or(false) {
        return Err(LOAD_CANCELLED.to_string());
    }
    let ext = path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let parsed = match ext.as_str() {
        "asc" => return asc::parse_with_progress(path, progress, cancel),
        "blf" => blf::parse(path),
        "pcap" | "pcapng" | "cap" => pcap::parse(path),
        "csv" => csv::parse(path),
        "mdf" | "mf4" | "dat" | "mdf4" => Err("MDF4 暂未支持（规划中）".into()),
        other => Err(format!("不支持的日志格式: .{other}")),
    }?;
    if let Some(cb) = progress {
        let total = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        cb(ParseProgress {
            bytes_read: total,
            bytes_total: total,
            frames: parsed.frames.len(),
        });
    }
    if cancel.map(|c| c.load(std::sync::atomic::Ordering::Relaxed)).unwrap_or(false) {
        return Err(LOAD_CANCELLED.to_string());
    }
    Ok(parsed)
}

/// Normalize a parsed log to the canonical timeline:
/// `base_unix` is the Unix time of frame ts = 0, frame timestamps are relative
/// to the first frame (or the earliest absolute time when available).
pub fn normalize(mut parsed: ParsedLog) -> ParsedLog {
    let base = parsed.base_unix;
    let has_abs_base = matches!(base, Some(b) if b.abs() > 1.0e8);
    let abs_embedded = !has_abs_base
        && matches!(base, Some(_))
        && parsed.frames.iter().any(|f| f.ts().abs() > 1.0e8);
    if has_abs_base || abs_embedded {
        let abs_ts = |f: &Frame| -> f64 {
            if has_abs_base {
                base.unwrap_or(0.0) + f.ts()
            } else {
                f.ts()
            }
        };
        let origin = parsed
            .frames
            .iter()
            .map(abs_ts)
            .fold(f64::INFINITY, f64::min);
        let origin = if origin.is_finite() { origin } else { 0.0 };
        for f in &mut parsed.frames {
            let t = abs_ts(f) - origin;
            match f {
                Frame::Can(c) => c.ts = t,
                Frame::Eth(e) => e.ts = t,
                Frame::Error(e) => e.ts = t,
            }
        }
        parsed.base_unix = Some(origin);
    } else {
        parsed.base_unix = None;
    }
    parsed
}

pub fn dlc_to_len(code: u8) -> usize {
    const TABLE: [usize; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 20, 24, 32, 48, 64];
    TABLE.get(code as usize).copied().unwrap_or(0)
}
