use std::path::Path;

use super::{EthFrame, Frame, ParsedLog};

#[derive(Clone, Debug, Default)]
pub struct EthInfo {
    pub valid: bool,
    pub dst_mac: String,
    pub src_mac: String,
    pub vlan: Option<u16>,
    pub vlan_pcp: Option<u8>,
    pub ethertype: u16,
    pub ethertype_name: &'static str,
    pub src_ip: String,
    pub dst_ip: String,
    pub protocol: String,
    pub app_name: String,
    pub src_port: Option<u16>,
    pub dst_port: Option<u16>,
    pub summary: String,
}

fn fmt_mac(b: &[u8]) -> String {
    b.iter()
        .map(|x| format!("{x:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}

fn ethertype_name(et: u16) -> &'static str {
    match et {
        0x0800 => "IPv4",
        0x0806 => "ARP",
        0x86DD => "IPv6",
        0x88CC => "LLDP",
        0x8100 | 0x88A8 => "VLAN",
        0x88E3 => "MRP",
        0x88E5 => "MACsec",
        _ => "其他",
    }
}

fn someip_app(sp: u16, dp: u16, payload: &[u8]) -> Option<String> {
    if payload.len() < 16 {
        return None;
    }
    let msg_id = u16::from_be_bytes([payload[0], payload[1]]);
    let length = u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]);
    if msg_id == 0xFFFF && sp == 30490 && dp == 30490 {
        Some("SOME/IP-SD".into())
    } else if length >= 8 && (payload.len() as u32) >= 8 + length {
        Some(format!("SOME/IP 0x{msg_id:04X}"))
    } else {
        None
    }
}

pub fn parse_eth(bytes: &[u8]) -> EthInfo {
    let mut info = EthInfo::default();
    if bytes.len() < 14 {
        info.summary = "短帧".into();
        info.protocol = "—".into();
        info.app_name = "短帧".into();
        return info;
    }
    info.valid = true;
    info.dst_mac = fmt_mac(&bytes[0..6]);
    info.src_mac = fmt_mac(&bytes[6..12]);
    let mut ethertype = u16::from_be_bytes([bytes[12], bytes[13]]);
    let mut l3 = 14usize;
    let mut summary = String::new();
    if ethertype == 0x8100 || ethertype == 0x88A8 {
        if bytes.len() < 18 {
            info.summary = "VLAN 短帧".into();
            info.protocol = "VLAN".into();
            info.app_name = "VLAN 短帧".into();
            return info;
        }
        let tci = u16::from_be_bytes([bytes[14], bytes[15]]);
        let vid = tci & 0x0FFF;
        info.vlan = Some(vid);
        info.vlan_pcp = Some(((tci >> 13) & 0x7) as u8);
        summary.push_str(&format!("VLAN {vid} "));
        ethertype = u16::from_be_bytes([bytes[16], bytes[17]]);
        l3 = 18;
    }
    info.ethertype = ethertype;
    info.ethertype_name = ethertype_name(ethertype);
    match ethertype {
        0x0800 => {
            let ip = &bytes[l3..];
            if ip.len() < 20 {
                summary.push_str("IPv4 短帧");
                info.protocol = "IPv4".into();
                info.app_name = "IPv4 短帧".into();
                info.summary = summary.trim_end().to_string();
                return info;
            }
            let ihl = ((ip[0] & 0x0F) as usize) * 4;
            let proto = ip[9];
            let src = format!("{}.{}.{}.{}", ip[12], ip[13], ip[14], ip[15]);
            let dst = format!("{}.{}.{}.{}", ip[16], ip[17], ip[18], ip[19]);
            info.src_ip = src.clone();
            info.dst_ip = dst.clone();
            summary.push_str(&format!("IPv4 {src}→{dst} "));
            if ihl >= 20 && ip.len() >= ihl + 8 && (proto == 6 || proto == 17) {
                let sp = u16::from_be_bytes([ip[ihl], ip[ihl + 1]]);
                let dp = u16::from_be_bytes([ip[ihl + 2], ip[ihl + 3]]);
                info.src_port = Some(sp);
                info.dst_port = Some(dp);
                let payload = &ip[ihl + 8..];
                if proto == 6 {
                    info.protocol = "TCP".into();
                    summary.push_str(&format!("TCP {sp}→{dp}"));
                    info.app_name = if sp == 13400 || dp == 13400 {
                        "DoIP".into()
                    } else {
                        "TCP".into()
                    };
                } else {
                    info.protocol = "UDP".into();
                    summary.push_str(&format!("UDP {sp}→{dp}"));
                    if let Some(app) = someip_app(sp, dp, payload) {
                        let short = if app.starts_with("SOME/IP-SD") {
                            "SOME/IP-SD".to_string()
                        } else {
                            "SOME/IP".to_string()
                        };
                        summary.push(' ');
                        summary.push_str(&app);
                        info.app_name = short;
                    } else if sp == 13400 || dp == 13400 {
                        info.app_name = "DoIP".into();
                    } else {
                        info.app_name = "UDP".into();
                    }
                }
            } else {
                info.protocol = match proto {
                    1 => "ICMP".into(),
                    2 => "IGMP".into(),
                    _ => "IPv4".into(),
                };
                info.app_name = info.protocol.clone();
                summary.push_str(&info.protocol);
            }
        }
        0x86DD => {
            let ip = &bytes[l3..];
            if ip.len() >= 40 {
                let next = ip[6];
                let mut src = [0u8; 16];
                src.copy_from_slice(&ip[8..24]);
                let mut dst = [0u8; 16];
                dst.copy_from_slice(&ip[24..40]);
                info.src_ip = std::net::Ipv6Addr::from(src).to_string();
                info.dst_ip = std::net::Ipv6Addr::from(dst).to_string();
                let proto_txt = match next {
                    6 => "TCP",
                    17 => "UDP",
                    58 => "ICMPv6",
                    _ => "",
                };
                info.protocol = if proto_txt.is_empty() {
                    format!("IPv6 next {next}")
                } else {
                    proto_txt.into()
                };
                info.app_name = info.protocol.clone();
                summary.push_str(&format!(
                    "IPv6 {}→{} {}",
                    info.src_ip, info.dst_ip, proto_txt
                ));
                if (next == 6 || next == 17) && ip.len() >= 48 {
                    let sp = u16::from_be_bytes([ip[40], ip[41]]);
                    let dp = u16::from_be_bytes([ip[42], ip[43]]);
                    info.src_port = Some(sp);
                    info.dst_port = Some(dp);
                    summary.push_str(&format!(" {sp}→{dp}"));
                    if next == 17 {
                        if let Some(app) = someip_app(sp, dp, &ip[48..]) {
                            info.app_name = if app.starts_with("SOME/IP-SD") {
                                "SOME/IP-SD".into()
                            } else {
                                "SOME/IP".into()
                            };
                            summary.push(' ');
                            summary.push_str(&app);
                        }
                    }
                }
            } else {
                summary.push_str("IPv6 短帧");
                info.protocol = "IPv6".into();
                info.app_name = "IPv6 短帧".into();
            }
        }
        0x0806 => {
            info.protocol = "ARP".into();
            info.app_name = "ARP".into();
            summary.push_str("ARP");
        }
        0x88CC => {
            info.protocol = "LLDP".into();
            info.app_name = "LLDP".into();
            summary.push_str("LLDP");
        }
        other => {
            info.protocol = format!("0x{other:04X}");
            info.app_name = info.ethertype_name.to_string();
            summary.push_str(&format!("EtherType 0x{other:04X}"));
        }
    }
    info.summary = summary.trim_end().to_string();
    info
}

pub fn describe_eth(bytes: &[u8]) -> String {
    parse_eth(bytes).summary
}

pub fn parse(path: &Path) -> Result<ParsedLog, String> {
    let data = std::fs::read(path).map_err(|e| format!("读取 pcap 失败: {e}"))?;
    if data.len() < 4 {
        return Err("文件过短".into());
    }
    let magic_le = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    if magic_le == 0x0A0D0D0A {
        parse_pcapng(&data)
    } else {
        parse_pcap_classic(&data)
    }
}

fn parse_pcap_classic(data: &[u8]) -> Result<ParsedLog, String> {
    if data.len() < 24 {
        return Err("pcap 头部不完整".into());
    }
    let magic = u32::from_le_bytes(data[0..4].try_into().unwrap());
    let (nanos, big_endian) = match magic {
        0xa1b2c3d4 => (false, false),
        0xa1b23c4d => (true, false),
        0xd4c3b2a1 => (false, true),
        0x4d3cb2a1 => (true, true),
        other => return Err(format!("未知 pcap magic: {other:#x}")),
    };

    let read_u32 = |off: usize| -> Result<u32, String> {
        let b: [u8; 4] = data
            .get(off..off + 4)
            .and_then(|s| s.try_into().ok())
            .ok_or_else(|| "pcap 数据截断".to_string())?;
        Ok(if big_endian {
            u32::from_be_bytes(b)
        } else {
            u32::from_le_bytes(b)
        })
    };

    let network = read_u32(20)?;
    let mut frames = Vec::new();
    let mut warnings = Vec::new();
    if network != 1 {
        warnings.push(format!(
            "pcap 链路类型为 {network}，仅解析 Ethernet(1)，非以太网帧已跳过"
        ));
    }

    let mut off = 24usize;
    while off + 16 <= data.len() {
        let sec = read_u32(off)?;
        let frac = read_u32(off + 4)?;
        let incl_len = read_u32(off + 8)? as usize;
        off += 16;
        let end = off.saturating_add(incl_len);
        if end > data.len() {
            warnings.push("pcap 末尾数据截断".into());
            break;
        }
        if network == 1 {
            let ts = sec as f64
                + frac as f64 / if nanos { 1_000_000_000.0 } else { 1_000_000.0 };
            frames.push(Frame::Eth(EthFrame {
                ts,
                channel: 1,
                bytes: data[off..end].to_vec(),
                dir_tx: None,
            }));
        }
        off = end;
    }

    Ok(ParsedLog {
        frames,
        warnings,
        format: "PCAP",
        base_unix: Some(0.0),
    })
}

struct Interface {
    linktype: u16,
    ts_resol: f64,
}

fn parse_pcapng(data: &[u8]) -> Result<ParsedLog, String> {
    let mut frames = Vec::new();
    let mut warnings = Vec::new();
    let mut interfaces: Vec<Interface> = Vec::new();
    let mut off = 0usize;
    let mut big_endian = false;

    while off + 12 <= data.len() {
        let block_type = u32::from_le_bytes(data[off..off + 4].try_into().unwrap());
        if block_type == 0x0A0D0D0A {
            // Section Header Block: determine endianness from byte-order magic.
            let bom: [u8; 4] = data
                .get(off + 8..off + 12)
                .and_then(|s| s.try_into().ok())
                .ok_or_else(|| "pcapng SHB 截断".to_string())?;
            big_endian = u32::from_be_bytes(bom) == 0x1A2B3C4D;
            interfaces.clear();
        }
        let rd_u32 = |pos: usize| -> u32 {
            let b: [u8; 4] = data[pos..pos + 4].try_into().unwrap();
            if big_endian {
                u32::from_be_bytes(b)
            } else {
                u32::from_le_bytes(b)
            }
        };
        let rd_u16 = |pos: usize| -> u16 {
            let b: [u8; 2] = data[pos..pos + 2].try_into().unwrap();
            if big_endian {
                u16::from_be_bytes(b)
            } else {
                u16::from_le_bytes(b)
            }
        };
        if off + 8 > data.len() {
            break;
        }
        let btype = if big_endian {
            u32::from_be_bytes(data[off..off + 4].try_into().unwrap())
        } else {
            u32::from_le_bytes(data[off..off + 4].try_into().unwrap())
        };
        let blen = rd_u32(off + 4) as usize;
        if blen < 12 || off + blen > data.len() {
            warnings.push("pcapng 块长度异常，停止解析".into());
            break;
        }
        let body = off + 8;
        let body_end = off + blen - 4;

        match btype {
            0x00000001 => {
                // Interface Description Block
                if body + 8 <= body_end {
                    let linktype = rd_u16(body);
                    let mut ts_resol = 1e-6;
                    let mut opt = body + 8;
                    while opt + 4 <= body_end {
                        let code = rd_u16(opt);
                        let olen = rd_u16(opt + 2) as usize;
                        opt += 4;
                        if code == 0 {
                            break;
                        }
                        if opt + olen > body_end {
                            break;
                        }
                        if code == 9 && olen >= 1 {
                            let v = data[opt];
                            if v & 0x80 != 0 {
                                ts_resol = 2f64.powi(-((v & 0x7F) as i32));
                            } else {
                                ts_resol = 10f64.powi(-(v as i32));
                            }
                        }
                        opt += (olen + 3) & !3;
                    }
                    interfaces.push(Interface { linktype, ts_resol });
                }
            }
            0x00000006 => {
                // Enhanced Packet Block
                if body + 20 <= body_end {
                    let iface = rd_u32(body) as usize;
                    let ts_high = rd_u32(body + 4) as u64;
                    let ts_low = rd_u32(body + 8) as u64;
                    let cap_len = rd_u32(body + 12) as usize;
                    let pkt = body + 20;
                    if pkt + cap_len <= body_end {
                        let (linktype, resol) = interfaces
                            .get(iface)
                            .map(|i| (i.linktype, i.ts_resol))
                            .unwrap_or((1, 1e-6));
                        if linktype == 1 {
                            let ts = ((ts_high << 32) | ts_low) as f64 * resol;
                            frames.push(Frame::Eth(EthFrame {
                                ts,
                                channel: (iface + 1) as u8,
                                bytes: data[pkt..pkt + cap_len].to_vec(),
                                dir_tx: None,
                            }));
                        } else if warnings.len() < 5 {
                            warnings.push(format!(
                                "pcapng 接口 {iface} 链路类型 {linktype} 非 Ethernet，已跳过"
                            ));
                        }
                    }
                }
            }
            0x00000003 => {
                // Simple Packet Block
                if body + 4 <= body_end {
                    let orig_len = rd_u32(body) as usize;
                    let cap_len = orig_len.min(body_end - (body + 4));
                    let (linktype, resol) = interfaces
                        .first()
                        .map(|i| (i.linktype, i.ts_resol))
                        .unwrap_or((1, 1e-6));
                    if linktype == 1 {
                        frames.push(Frame::Eth(EthFrame {
                            ts: 0.0,
                            channel: 1,
                            bytes: data[body + 4..body + 4 + cap_len].to_vec(),
                            dir_tx: None,
                        }));
                    }
                }
            }
            0x00000002 => {
                // Obsolete Packet Block
                if body + 20 <= body_end {
                    let iface = rd_u16(body) as usize;
                    let ts_high = rd_u32(body + 4) as u64;
                    let ts_low = rd_u32(body + 8) as u64;
                    let cap_len = rd_u32(body + 12) as usize;
                    let pkt = body + 20;
                    if pkt + cap_len <= body_end {
                        let (linktype, resol) = interfaces
                            .get(iface)
                            .map(|i| (i.linktype, i.ts_resol))
                            .unwrap_or((1, 1e-6));
                        if linktype == 1 {
                            let ts = ((ts_high << 32) | ts_low) as f64 * resol;
                            frames.push(Frame::Eth(EthFrame {
                                ts,
                                channel: (iface + 1) as u8,
                                bytes: data[pkt..pkt + cap_len].to_vec(),
                                dir_tx: None,
                            }));
                        }
                    }
                }
            }
            _ => {}
        }
        let _ = block_type;
        off += blen;
    }

    Ok(ParsedLog {
        frames,
        warnings,
        format: "PCAPNG",
        base_unix: Some(0.0),
    })
}
