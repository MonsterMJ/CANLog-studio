//! Busload estimation shared by Statistics (log frames) and DBC Editor (DBC cycle times).

use crate::dbc::{Database, Message};

/// Bit stuffing cannot be recovered from DBC or log payloads; use a fixed 10% allowance.
pub const STUFF_FACTOR: f64 = 1.1;

#[derive(Clone, Copy, Debug, Default)]
pub struct FrameBits {
    pub nominal: f64,
    pub data: f64,
}

/// Frame bit count including the stuffing allowance.
///
/// Classic CAN: std 47 + 8N bits, ext 67 + 8N bits (SOF..IFS).
/// CAN FD: arb phase runs up to BRS at nominal bitrate, data phase runs from ESI through the
/// CRC sequence at data bitrate; trailer (CRC delimiter, ACK, EOF, IFS) is back at nominal.
pub fn frame_bits(extended: bool, fd: bool, brs: bool, payload_len: usize) -> FrameBits {
    let n = payload_len.min(64) as f64;
    if !fd {
        let base = if extended { 67.0 } else { 47.0 } + 8.0 * n;
        return FrameBits {
            nominal: base * STUFF_FACTOR,
            data: 0.0,
        };
    }
    let head = if extended { 36.0 } else { 17.0 };
    let crc = if n > 16.0 { 21.0 } else { 17.0 };
    // ESI(1) + DLC(4) + payload + stuff count(3) + parity(1) + CRC
    let data_phase = 9.0 + 8.0 * n + crc;
    // CRC delimiter(1) + ACK(2) + EOF(7) + IFS(3)
    let trailer = 13.0;
    if brs {
        FrameBits {
            nominal: (head + trailer) * STUFF_FACTOR,
            data: data_phase * STUFF_FACTOR,
        }
    } else {
        FrameBits {
            nominal: (head + data_phase + trailer) * STUFF_FACTOR,
            data: 0.0,
        }
    }
}

/// Time on the wire for one frame in seconds. Returns (seconds, estimated).
pub fn frame_time(
    bits: FrameBits,
    nominal_bps: Option<f64>,
    data_bps: Option<f64>,
) -> Option<(f64, bool)> {
    let nom = nominal_bps?;
    if nom <= 0.0 {
        return None;
    }
    if bits.data > 0.0 {
        let (rate, estimated) = match data_bps {
            Some(d) if d > 0.0 => (d, false),
            _ => (nom, true),
        };
        Some((bits.nominal / nom + bits.data / rate, estimated))
    } else {
        Some(((bits.nominal + bits.data) / nom, false))
    }
}

pub fn format_bitrate(bps: u32) -> String {
    let v = bps as f64;
    if v >= 1_000_000.0 {
        let m = v / 1_000_000.0;
        if (m - m.round()).abs() < 1e-6 {
            format!("{} Mbit/s", m.round() as i64)
        } else {
            format!("{m:.3} Mbit/s")
        }
    } else if v >= 1_000.0 {
        let k = v / 1_000.0;
        if (k - k.round()).abs() < 1e-6 {
            format!("{} kbit/s", k.round() as i64)
        } else {
            format!("{k:.1} kbit/s")
        }
    } else {
        format!("{} bit/s", bps)
    }
}

pub fn parse_bitrate_value(raw: &str) -> Option<u32> {
    let v: f64 = raw.trim().trim_matches('"').parse().ok()?;
    if !(v > 0.0) {
        return None;
    }
    // Vector DBCs usually store bit/s, a few tools write kbit/s.
    let bps = if v < 100_000.0 { v * 1000.0 } else { v };
    Some(bps.round() as u32)
}

/// Bitrate typed by a user into the DBC Editor dialog: bare numbers are kbit/s (matching the
/// field label), units such as "500 kbit/s", "2 Mbit/s" and "500000 bit/s" are accepted too.
pub fn parse_bitrate_input(raw: &str) -> Option<u32> {
    let s = raw.trim().to_ascii_lowercase().replace(' ', "");
    if s.is_empty() {
        return None;
    }
    let bps = if let Some(v) = s
        .strip_suffix("mbit/s")
        .or_else(|| s.strip_suffix("mbps"))
        .or_else(|| s.strip_suffix('m'))
    {
        v.parse::<f64>().ok()? * 1_000_000.0
    } else if let Some(v) = s
        .strip_suffix("kbit/s")
        .or_else(|| s.strip_suffix("kbps"))
        .or_else(|| s.strip_suffix('k'))
    {
        v.parse::<f64>().ok()? * 1_000.0
    } else if let Some(v) = s.strip_suffix("bit/s").or_else(|| s.strip_suffix("bps")) {
        v.parse::<f64>().ok()?
    } else {
        let v: f64 = s.parse().ok()?;
        if !(v > 0.0) {
            return None;
        }
        v * 1_000.0
    };
    if !(bps.is_finite() && bps > 0.0 && bps <= 100_000_000.0) {
        return None;
    }
    Some(bps.round() as u32)
}

fn network_attr<'a>(db: &'a Database, names: &[&str]) -> Option<&'a str> {
    names.iter().find_map(|name| {
        db.network_attrs
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(name))
            .map(|a| a.value.as_str())
    })
}

impl Database {
    pub fn nominal_bitrate(&self) -> Option<u32> {
        if let Some(b) = self.baudrate {
            return Some(b);
        }
        let raw = network_attr(
            self,
            &["Baudrate", "NominalBaudrate", "NominalBitrate", "Bitrate"],
        )?;
        parse_bitrate_value(raw)
    }

    pub fn data_bitrate(&self) -> Option<u32> {
        let raw = network_attr(
            self,
            &[
                "DataRate",
                "DataBaudrate",
                "DataBaudRate",
                "DataBitrate",
                "FDBaudrate",
                "FDBitrate",
                "BaudrateData",
                "DataPhaseBitrate",
            ],
        )?;
        parse_bitrate_value(raw)
    }

    pub fn is_fd_bus(&self) -> bool {
        if self
            .network_attrs
            .iter()
            .any(|a| a.name.eq_ignore_ascii_case("BusType") && a.value.to_ascii_lowercase().contains("fd"))
        {
            return true;
        }
        self.data_bitrate().is_some() || self.messages.iter().any(|m| m.fd)
    }

    fn bo_attr_raw(&self, msg: &Message, name: &str) -> Option<String> {
        let raw = msg
            .attrs
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(name))
            .map(|a| a.value.as_str())
            .or_else(|| {
                self.attr_defs
                    .iter()
                    .find(|d| d.name.eq_ignore_ascii_case(name) && d.has_default)
                    .map(|d| d.default.as_str())
            })?;
        Some(raw.trim().trim_matches('"').to_string())
    }

    /// GenMsgSendType as text: BA_ values are often enum indices (0,1,5,...) that must be
    /// resolved through the ENUM attribute definition.
    pub fn send_type_text(&self, msg: &Message) -> String {
        let Some(raw) = self.bo_attr_raw(msg, "GenMsgSendType") else {
            return String::new();
        };
        if let Ok(idx) = raw.parse::<usize>() {
            if let Some(def) = self
                .attr_defs
                .iter()
                .find(|d| d.name.eq_ignore_ascii_case("GenMsgSendType"))
            {
                if let Some(v) = def.enum_values.get(idx) {
                    return v.clone();
                }
            }
        }
        raw
    }

    /// Periodic cycle used for static busload: only GenMsgCycleTime is the message period.
    /// GenMsgCycleTimeFast alone is the fast retransmit interval of event-triggered messages
    /// (e.g. GenMsgSendType=Event with GenMsgNrOfRepetition), never a continuous cycle.
    pub fn message_cycle(&self, msg: &Message) -> DbcCycle {
        let get = |name: &str| -> Option<f64> {
            let raw = self.bo_attr_raw(msg, name)?;
            let v: f64 = raw.parse().ok()?;
            if v > 0.0 {
                Some(v)
            } else {
                None
            }
        };
        if let Some(n) = get("GenMsgCycleTime") {
            return DbcCycle {
                ms: Some(n),
                excluded: None,
            };
        }
        if get("GenMsgCycleTimeFast").is_some() {
            let send_text = self.send_type_text(msg);
            let reason = if send_text.is_empty() {
                "仅有 GenMsgCycleTimeFast（无 GenMsgCycleTime），不计入周期负载".to_string()
            } else {
                format!(
                    "仅有 GenMsgCycleTimeFast（GenMsgSendType={send_text}），不计入周期负载"
                )
            };
            return DbcCycle {
                ms: None,
                excluded: Some(reason),
            };
        }
        DbcCycle::default()
    }

    pub fn message_cycle_ms(&self, msg: &Message) -> Option<f64> {
        self.message_cycle(msg).ms
    }
}

#[derive(Clone, Debug, Default)]
pub struct DbcCycle {
    pub ms: Option<f64>,
    /// Set when the message is intentionally left out of the periodic load.
    pub excluded: Option<String>,
}

#[derive(Clone, Debug)]
pub struct DbcMessageLoad {
    pub name: String,
    pub id: u32,
    pub extended: bool,
    pub payload_len: usize,
    pub cycle_ms: Option<f64>,
    pub fd: bool,
    pub brs: bool,
    pub nominal_bits: f64,
    pub data_bits: f64,
    pub load_pct: Option<f64>,
    pub skip_reason: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct DbcBusload {
    pub nominal_bitrate: Option<u32>,
    pub data_bitrate: Option<u32>,
    pub is_fd: bool,
    pub total_pct: Option<f64>,
    pub counted: usize,
    pub skipped: usize,
    /// Messages with only GenMsgCycleTimeFast (event-triggered retransmits), left out on purpose.
    pub fast_only_excluded: usize,
    pub items: Vec<DbcMessageLoad>,
}

/// Static busload from DBC cycle times (GenMsgCycleTime / GenMsgCycleTimeFast) and DLC.
pub fn dbc_static_busload(db: &Database) -> DbcBusload {
    dbc_static_busload_with_rates(db, None, None)
}

/// Same as [`dbc_static_busload`], with optional manual bitrates (bit/s) that take precedence
/// over BS_ / network attributes when the DBC does not declare them.
pub fn dbc_static_busload_with_rates(
    db: &Database,
    nominal_override: Option<u32>,
    data_override: Option<u32>,
) -> DbcBusload {
    let nominal = nominal_override
        .filter(|v| *v > 0)
        .or_else(|| db.nominal_bitrate());
    let data = data_override
        .filter(|v| *v > 0)
        .or_else(|| db.data_bitrate());
    let is_fd = db.is_fd_bus();
    let mut items = Vec::with_capacity(db.messages.len());
    let mut total = 0.0;
    let mut any_counted = false;
    for m in &db.messages {
        let cyc = db.message_cycle(m);
        let cycle = cyc.ms;
        let payload_len = m.dlc.min(64) as usize;
        let fd = m.fd;
        let brs = fd && is_fd && data.is_some();
        let bits = frame_bits(m.extended, fd, brs, payload_len);
        let mut skip_reason = cyc.excluded.clone();
        let mut load_pct = None;
        if skip_reason.is_none() {
            let mut missing: Vec<&str> = Vec::new();
            if nominal.is_none() {
                missing.push("缺少标称波特率");
            }
            if cycle.is_none() {
                missing.push("缺少周期属性");
            }
            if fd && is_fd && data.is_none() {
                missing.push("缺少 CAN FD 数据波特率");
            }
            if !missing.is_empty() {
                skip_reason = Some(missing.join("、"));
            } else if let (Some(nom), Some(c)) = (nominal, cycle) {
                let nom_f = nom as f64;
                let data_f = data.map(|d| d as f64).unwrap_or(nom_f);
                let t = bits.nominal / nom_f + bits.data / data_f;
                let pct = t * (1000.0 / c) * 100.0;
                load_pct = Some(pct);
                total += pct;
                any_counted = true;
            }
        }
        items.push(DbcMessageLoad {
            name: m.name.clone(),
            id: m.id,
            extended: m.extended,
            payload_len,
            cycle_ms: cycle,
            fd,
            brs,
            nominal_bits: bits.nominal,
            data_bits: bits.data,
            load_pct,
            skip_reason,
        });
    }
    let counted = items.iter().filter(|i| i.load_pct.is_some()).count();
    let fast_only_excluded = db
        .messages
        .iter()
        .filter(|m| db.message_cycle(m).excluded.is_some())
        .count();
    DbcBusload {
        nominal_bitrate: nominal,
        data_bitrate: data,
        is_fd,
        total_pct: if any_counted { Some(total) } else { None },
        counted,
        skipped: items.len() - counted,
        fast_only_excluded,
        items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitrate_input_units() {
        assert_eq!(parse_bitrate_input("500"), Some(500_000));
        assert_eq!(parse_bitrate_input(" 2000 "), Some(2_000_000));
        assert_eq!(parse_bitrate_input("500 kbit/s"), Some(500_000));
        assert_eq!(parse_bitrate_input("125kbps"), Some(125_000));
        assert_eq!(parse_bitrate_input("2 Mbit/s"), Some(2_000_000));
        assert_eq!(parse_bitrate_input("5M"), Some(5_000_000));
        assert_eq!(parse_bitrate_input("500000 bit/s"), Some(500_000));
        assert_eq!(parse_bitrate_input("1.5 m"), Some(1_500_000));
    }

    #[test]
    fn bitrate_input_rejects_bad_values() {
        for bad in ["", "  ", "abc", "0", "-500", "nan", "inf", "2000000", "kbit/s"] {
            assert_eq!(parse_bitrate_input(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn event_messages_are_not_periodic_load() {
        let text = r#"VERSION ""

NS_ :

BS_:

BU_: ECU

BO_ 256 FixedMsg: 8 ECU
 SG_ SigA : 0|8@1+ (1,0) [0|255] "" ECU

BO_ 257 EventMsg: 8 ECU
 SG_ SigB : 0|8@1+ (1,0) [0|255] "" ECU

BO_ 258 EventPerMsg: 8 ECU
 SG_ SigC : 0|8@1+ (1,0) [0|255] "" ECU

BO_ 259 FastCyclicMsg: 8 ECU
 SG_ SigD : 0|8@1+ (1,0) [0|255] "" ECU

BO_ 260 FastNoType: 8 ECU
 SG_ SigE : 0|8@1+ (1,0) [0|255] "" ECU

BA_DEF_ BO_ "GenMsgSendType" ENUM "FixedPeriodic","Event","EnabledPeriodic","Enable","NotUsed","EventPeriodic","NotUsed","NotUsed","NoMsgSendType","CyclicFast" ;
BA_DEF_ BO_ "GenMsgCycleTime" INT 0 10000 ;
BA_DEF_ BO_ "GenMsgCycleTimeFast" INT 0 10000 ;
BA_DEF_DEF_ "GenMsgSendType" "NoMsgSendType";
BA_DEF_DEF_ "GenMsgCycleTime" 0 ;
BA_DEF_DEF_ "GenMsgCycleTimeFast" 0 ;
BA_ "GenMsgSendType" BO_ 256 0;
BA_ "GenMsgSendType" BO_ 257 1;
BA_ "GenMsgSendType" BO_ 258 5;
BA_ "GenMsgSendType" BO_ 259 9;
BA_ "GenMsgCycleTime" BO_ 256 100;
BA_ "GenMsgCycleTimeFast" BO_ 257 10;
BA_ "GenMsgCycleTime" BO_ 258 100;
BA_ "GenMsgCycleTimeFast" BO_ 258 10;
BA_ "GenMsgCycleTime" BO_ 259 100;
BA_ "GenMsgCycleTimeFast" BO_ 259 20;
BA_ "GenMsgCycleTimeFast" BO_ 260 10;
"#;
        let db = crate::dbc::Database::parse(std::path::Path::new("test.dbc"), text).unwrap();
        let bl = dbc_static_busload_with_rates(&db, Some(500_000), None);
        let total = bl.total_pct.expect("total");
        // GenMsgCycleTime is the period: three 100ms 8-byte classic frames = 3 * 0.2442%
        assert!((total - 0.7326).abs() < 1e-3, "total={total}");
        assert_eq!(bl.counted, 3);
        assert_eq!(bl.skipped, 2);
        assert_eq!(bl.fast_only_excluded, 2);
        let find = |name: &str| bl.items.iter().find(|i| i.name == name).unwrap();
        assert_eq!(find("FixedMsg").cycle_ms, Some(100.0));
        assert_eq!(find("EventPerMsg").cycle_ms, Some(100.0));
        // GenMsgCycleTime wins even when GenMsgCycleTimeFast and a "fast" send type exist
        assert_eq!(find("FastCyclicMsg").cycle_ms, Some(100.0));
        assert_eq!(find("EventMsg").cycle_ms, None);
        assert!(find("EventMsg")
            .skip_reason
            .as_deref()
            .unwrap()
            .contains("GenMsgSendType=Event"));
        assert_eq!(find("FastNoType").cycle_ms, None);
        assert!(find("FastNoType")
            .skip_reason
            .as_deref()
            .unwrap()
            .contains("GenMsgCycleTimeFast"));
    }
}
