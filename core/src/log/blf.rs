use std::io::Read;
use std::path::Path;

use super::{dlc_to_len, CanData, CanFrame, ErrorFrame, EthFrame, Frame, ParsedLog};

const CAN_MESSAGE: u32 = 1;
const LOG_CONTAINER: u32 = 10;
const ETHERNET_FRAME: u32 = 71;
const CAN_ERROR_EXT: u32 = 73;
const CAN_MESSAGE2: u32 = 86;
const CAN_FD_MESSAGE: u32 = 100;
const CAN_FD_MESSAGE_64: u32 = 101;
const ETHERNET_FRAME_EX: u32 = 120;

pub fn parse(path: &Path) -> Result<ParsedLog, String> {
    let data = std::fs::read(path).map_err(|e| format!("读取 BLF 失败: {e}"))?;
    if data.len() < 144 || &data[0..4] != b"LOGG" {
        return Err("不是有效的 BLF 文件（缺少 LOGG 头）".into());
    }
    let header_size = u32_le(&data, 4).unwrap_or(144) as usize;
    let start_ts = systemtime_to_unix(&data[40..56]);

    let mut frames = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut unknown_types: Vec<u32> = Vec::new();
    let mut tail: Vec<u8> = Vec::new();

    let mut off = header_size.max(144);
    while off + 16 <= data.len() {
        let sig = &data[off..off + 4];
        if sig != b"LOBJ" {
            warnings.push(format!("BLF 偏移 {off} 处对象签名异常，停止解析"));
            break;
        }
        let obj_start = off;
        let obj_size = u32_le(&data, off + 8).unwrap_or(0) as usize;
        let obj_type = u32_le(&data, off + 12).unwrap_or(0);
        if obj_size < 16 || off + obj_size > data.len() {
            warnings.push("BLF 末尾对象截断".into());
            break;
        }
        let body = &data[off + 16..off + obj_size];
        off += obj_size + (obj_size % 4);

        if obj_type == LOG_CONTAINER {
            if body.len() < 16 {
                continue;
            }
            let method = u16_le(body, 0).unwrap_or(0);
            let compressed = &body[16..];
            let plain: Vec<u8> = match method {
                0 => compressed.to_vec(),
                2 => {
                    let mut out = Vec::new();
                    let mut dec = flate2::read::ZlibDecoder::new(compressed);
                    if dec.read_to_end(&mut out).is_err() {
                        warnings.push("BLF 容器解压失败，跳过该容器".into());
                        continue;
                    }
                    out
                }
                other => {
                    warnings.push(format!("BLF 未知压缩方式 {other}，跳过该容器"));
                    continue;
                }
            };
            tail.extend_from_slice(&plain);
            parse_stream(
                &mut tail,
                start_ts,
                &mut frames,
                &mut warnings,
                &mut unknown_types,
            );
        } else {
            let mut single = data[obj_start..obj_start + obj_size].to_vec();
            parse_stream(
                &mut single,
                start_ts,
                &mut frames,
                &mut warnings,
                &mut unknown_types,
            );
        }
    }

    if !unknown_types.is_empty() {
        unknown_types.sort_unstable();
        unknown_types.dedup();
        let list: Vec<String> = unknown_types.iter().map(|t| t.to_string()).collect();
        warnings.push(format!(
            "BLF 中有未解析的对象类型（已忽略）: {}",
            list.join(", ")
        ));
    }

    Ok(ParsedLog {
        frames,
        warnings,
        format: "BLF",
        base_unix: Some(0.0),
    })
}

fn parse_stream(
    buf: &mut Vec<u8>,
    start_ts: f64,
    frames: &mut Vec<Frame>,
    warnings: &mut Vec<String>,
    unknown_types: &mut Vec<u32>,
) {
    let mut pos = 0usize;
    loop {
        if pos + 4 > buf.len() {
            break;
        }
        let search_end = (pos + 8).min(buf.len());
        let found = buf[pos..search_end]
            .windows(4)
            .position(|w| w == b"LOBJ")
            .map(|p| pos + p);
        let obj_pos = match found {
            Some(p) => p,
            None => {
                if buf.len() - pos <= 7 {
                    break;
                }
                warnings.push(format!("BLF 流偏移 {pos} 附近未找到对象签名，跳过 4 字节"));
                pos += 4;
                continue;
            }
        };
        if obj_pos + 16 > buf.len() {
            break;
        }
        let obj_size = u32_le(buf, obj_pos + 8).unwrap_or(0) as usize;
        if obj_size < 16 {
            warnings.push(format!("BLF 对象大小异常 ({obj_size})，跳过"));
            pos = obj_pos + 4;
            continue;
        }
        if obj_pos + obj_size > buf.len() {
            pos = obj_pos;
            break;
        }
        parse_object(
            &buf[obj_pos..obj_pos + obj_size],
            start_ts,
            frames,
            warnings,
            unknown_types,
        );
        pos = obj_pos + obj_size;
    }
    if pos > 0 {
        if pos >= buf.len() {
            buf.clear();
        } else {
            buf.drain(..pos);
        }
    }
}

fn parse_object(
    obj: &[u8],
    start_ts: f64,
    frames: &mut Vec<Frame>,
    warnings: &mut Vec<String>,
    unknown_types: &mut Vec<u32>,
) {
    let obj_size = obj.len();
    let header_version = u16_le(obj, 6).unwrap_or(0);
    let obj_type = u32_le(obj, 12).unwrap_or(0);
    let header_extra = match header_version {
        1 => 16usize,
        2 => 24usize,
        3 => 16usize,
        _ => {
            warnings.push(format!("BLF 未知对象头版本 {header_version}"));
            return;
        }
    };
    let hdr_start = 16usize;
    if hdr_start + header_extra > obj_size {
        return;
    }
    let flags = u32_le(obj, hdr_start).unwrap_or(0);
    let raw_ts = u64_le(obj, hdr_start + 8).unwrap_or(0);
    let factor = if flags == 1 { 1e-5 } else { 1e-9 };
    let ts = start_ts + raw_ts as f64 * factor;
    let payload_start = hdr_start + header_extra;
    let payload = &obj[payload_start..obj_size];
        match obj_type {
            CAN_MESSAGE | CAN_MESSAGE2 => {
                if payload.len() >= 16 {
                    let channel = u16_le(payload, 0).unwrap_or(1) as u8;
                    let cflags = payload[2];
                    let dlc = payload[3];
                    let raw_id = u32_le(payload, 4).unwrap_or(0);
                    let end = (8 + dlc as usize).min(16);
                    frames.push(Frame::Can(CanFrame {
                        ts,
                        channel,
                        id: raw_id & 0x1FFF_FFFF,
                        extended: raw_id & 0x8000_0000 != 0,
                        fd: false,
                        brs: false,
                        remote: cflags & 0x80 != 0,
                        dir_tx: Some(cflags & 0x01 != 0),
                        data: CanData::from_slice(&payload[8..end]),
                    }));
                }
            }
            CAN_FD_MESSAGE => {
                if payload.len() >= 84 {
                    let channel = u16_le(payload, 0).unwrap_or(1) as u8;
                    let cflags = payload[2];
                    let _dlc_code = payload[3];
                    let raw_id = u32_le(payload, 4).unwrap_or(0);
                    let fd_flags = payload[13];
                    let valid_bytes = payload[14] as usize;
                    let len = valid_bytes.min(64).min(payload.len() - 20);
                    frames.push(Frame::Can(CanFrame {
                        ts,
                        channel,
                        id: raw_id & 0x1FFF_FFFF,
                        extended: raw_id & 0x8000_0000 != 0,
                        fd: fd_flags & 0x01 != 0,
                        brs: fd_flags & 0x02 != 0,
                        remote: cflags & 0x80 != 0,
                        dir_tx: Some(cflags & 0x01 != 0),
                        data: CanData::from_slice(&payload[20..20 + len]),
                    }));
                }
            }
            CAN_FD_MESSAGE_64 => {
                if payload.len() >= 40 {
                    let channel = payload[0];
                    let dlc_code = payload[1];
                    let valid_bytes = payload[2] as usize;
                    let raw_id = u32_le(payload, 4).unwrap_or(0);
                    let fd_flags = u32_le(payload, 12).unwrap_or(0);
                    let direction = payload[34];
                    let total_len = valid_bytes.min(64);
                    let n = total_len.min(payload.len() - 40);
                    let mut raw = [0u8; 64];
                    raw[..n].copy_from_slice(&payload[40..40 + n]);
                    let data = CanData::from_slice(&raw[..total_len]);
                    let _ = dlc_to_len(dlc_code);
                    frames.push(Frame::Can(CanFrame {
                        ts,
                        channel,
                        id: raw_id & 0x1FFF_FFFF,
                        extended: raw_id & 0x8000_0000 != 0,
                        fd: fd_flags & 0x1000 != 0,
                        brs: fd_flags & 0x2000 != 0,
                        remote: fd_flags & 0x0010 != 0,
                        dir_tx: Some(direction == 1),
                        data,
                    }));
                }
            }
            ETHERNET_FRAME => {
                if payload.len() >= 32 {
                    let src = &payload[0..6];
                    let channel = u16_le(payload, 6).unwrap_or(1) as u8;
                    let dst = &payload[8..14];
                    let _direction = u16_le(payload, 14).unwrap_or(0);
                    let ethtype = u16_le(payload, 16).unwrap_or(0);
                    let tpid = u16_le(payload, 18).unwrap_or(0);
                    let tci = u16_le(payload, 20).unwrap_or(0);
                    let payload_len = u16_le(payload, 22).unwrap_or(0) as usize;
                    let avail = payload.len().saturating_sub(32);
                    let n = payload_len.min(avail);
                    let mut bytes = Vec::with_capacity(18 + n);
                    bytes.extend_from_slice(dst);
                    bytes.extend_from_slice(src);
                    if tpid != 0 {
                        bytes.extend_from_slice(&tpid.to_be_bytes());
                        bytes.extend_from_slice(&tci.to_be_bytes());
                        bytes.extend_from_slice(&ethtype.to_be_bytes());
                    } else {
                        bytes.extend_from_slice(&ethtype.to_be_bytes());
                    }
                    bytes.extend_from_slice(&payload[32..32 + n]);
                    frames.push(Frame::Eth(EthFrame {
                        ts,
                        channel,
                        bytes,
                        dir_tx: Some(_direction == 1),
                    }));
                }
            }
            ETHERNET_FRAME_EX => {
                if payload.len() >= 32 {
                    let channel = u16_le(payload, 4).unwrap_or(1) as u8;
                    let frame_length = u16_le(payload, 22).unwrap_or(0) as usize;
                    let avail = payload.len().saturating_sub(32);
                    let n = frame_length.min(avail);
                    frames.push(Frame::Eth(EthFrame {
                        ts,
                        channel,
                        bytes: payload[32..32 + n].to_vec(),
                        dir_tx: None,
                    }));
                }
            }
            CAN_ERROR_EXT => {
                let channel = u16_le(payload, 0).unwrap_or(0) as u8;
                frames.push(Frame::Error(ErrorFrame {
                    ts,
                    channel,
                    text: "CAN Error".into(),
                }));
            }
            _ => {
                if obj_type != LOG_CONTAINER && obj_type != 0 {
                    unknown_types.push(obj_type);
                }
            }
        }
}

fn systemtime_to_unix(bytes: &[u8]) -> f64 {
    if bytes.len() < 16 {
        return 0.0;
    }
    let y = u16_le(bytes, 0).unwrap_or(0) as i64;
    let m = u16_le(bytes, 2).unwrap_or(0) as u32;
    let d = u16_le(bytes, 6).unwrap_or(0) as u32;
    let h = u16_le(bytes, 8).unwrap_or(0) as u32;
    let mi = u16_le(bytes, 10).unwrap_or(0) as u32;
    let s = u16_le(bytes, 12).unwrap_or(0) as u32;
    let ms = u16_le(bytes, 14).unwrap_or(0) as u32;
    if !(1980..=2200).contains(&y) || !(1..=12).contains(&m) || d == 0 {
        return 0.0;
    }
    let days = days_from_civil(y, m, d);
    (days * 86400 + h as i64 * 3600 + mi as i64 * 60 + s as i64) as f64 + ms as f64 / 1000.0
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((m as i64) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn u16_le(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}

fn u32_le(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn u64_le(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        let mut a = [0u8; 8];
        a.copy_from_slice(s);
        u64::from_le_bytes(a)
    })
}
