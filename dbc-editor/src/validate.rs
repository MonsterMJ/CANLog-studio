use std::collections::{HashMap, HashSet};

use canlog_core::busload;
use canlog_core::dbc::{signal_bit_positions, Database, Message, MuxType, Signal};

/// CANdb++ consistency check "Long CANdb symbol": names are limited to 32 characters.
const MAX_SYMBOL_LEN: usize = 32;

fn symbol_too_long(s: &str) -> bool {
    s.chars().count() > MAX_SYMBOL_LEN
}

fn preview(s: &str, max: usize) -> String {
    let count = s.chars().count();
    let mut out: String = s.chars().take(max).collect();
    if count > max {
        out.push('…');
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Severity::Error => "错误",
            Severity::Warning => "警告",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub severity: Severity,
    pub code: &'static str,
    pub text: String,
    pub message: Option<usize>,
    pub signal: Option<usize>,
}

fn active_at(sig: &Signal, mux: Option<u64>) -> bool {
    match sig.mux {
        MuxType::None | MuxType::Multiplexor => true,
        MuxType::Multiplexed(v) | MuxType::MultiplexedAndMultiplexor(v) => mux == Some(v),
    }
}

fn mux_candidates(msg: &Message) -> Vec<Option<u64>> {
    let mut out = vec![None];
    for s in &msg.signals {
        match s.mux {
            MuxType::Multiplexed(v) | MuxType::MultiplexedAndMultiplexor(v) => {
                let o = Some(v);
                if !out.contains(&o) {
                    out.push(o);
                }
            }
            _ => {}
        }
    }
    out
}

pub fn validate(db: &Database) -> Vec<Issue> {
    let mut issues: Vec<Issue> = Vec::new();

    // Network-level: prerequisites for static busload
    if db.nominal_bitrate().is_none() {
        issues.push(Issue {
            severity: Severity::Warning,
            code: "BITRATE",
            text: "网络未声明标称波特率（BS_ 为空且无 Baudrate/Bitrate 属性），静态 Busload 无法估算"
                .into(),
            message: None,
            signal: None,
        });
    }
    if db.is_fd_bus() && db.data_bitrate().is_none() {
        issues.push(Issue {
            severity: Severity::Warning,
            code: "DATA_BITRATE",
            text: "网络包含 CAN FD 报文，但未声明数据波特率（无 DataRate/FDBaudrate 属性），CAN FD 数据段耗时无法估算"
                .into(),
            message: None,
            signal: None,
        });
    }

    let node_set: HashSet<&str> = db.nodes.iter().map(|n| n.name.as_str()).collect();
    // ID conflicts and message-level checks
    let mut ids: HashMap<(u32, bool), usize> = HashMap::new();
    let mut names: HashMap<&str, usize> = HashMap::new();
    for (mi, m) in db.messages.iter().enumerate() {
        if let Some(&first) = ids.get(&(m.id, m.extended)) {
            issues.push(Issue {
                severity: Severity::Error,
                code: "ID",
                text: format!(
                    "ID 冲突: 报文 {} 与 {} 共用 {}0x{:X}",
                    db.messages[first].name,
                    m.name,
                    if m.extended { "扩展帧 " } else { "" },
                    m.id
                ),
                message: Some(mi),
                signal: None,
            });
        } else {
            ids.insert((m.id, m.extended), mi);
        }
        if let Some(&first) = names.get(m.name.as_str()) {
            issues.push(Issue {
                severity: Severity::Warning,
                code: "NAME",
                text: format!(
                    "报文名称重复: {}（与报文 #{} 同名）",
                    m.name,
                    first + 1
                ),
                message: Some(mi),
                signal: None,
            });
        } else {
            names.insert(m.name.as_str(), mi);
        }
        if symbol_too_long(&m.name) {
            issues.push(Issue {
                severity: Severity::Warning,
                code: "MSG_SYMBOL",
                text: format!(
                    "报文名过长（{} 字符，上限 {MAX_SYMBOL_LEN}）: {}",
                    m.name.chars().count(),
                    m.name
                ),
                message: Some(mi),
                signal: None,
            });
        }
        if !m.sender.is_empty() && m.sender != "Vector__XXX" && !node_set.contains(m.sender.as_str()) {
            issues.push(Issue {
                severity: Severity::Warning,
                code: "MSG_NODE",
                text: format!(
                    "报文 {} 的发送节点 {} 未在 BU_ 节点列表中定义",
                    m.name, m.sender
                ),
                message: Some(mi),
                signal: None,
            });
        }
        let send_type = db.send_type_text(m);
        let st = send_type.to_ascii_lowercase();
        if (st.contains("periodic") || st.contains("cyclic")) && db.message_cycle(m).ms.is_none() {
            issues.push(Issue {
                severity: Severity::Warning,
                code: "CYCLE",
                text: format!(
                    "周期型报文 {} 缺少有效的 GenMsgCycleTime（GenMsgSendType={}）",
                    m.name,
                    if send_type.is_empty() { "?" } else { &send_type }
                ),
                message: Some(mi),
                signal: None,
            });
        }
        if m.dlc > 64 {
            issues.push(Issue {
                severity: Severity::Error,
                code: "DLC",
                text: format!("报文 {} DLC={} 超出最大 64 字节", m.name, m.dlc),
                message: Some(mi),
                signal: None,
            });
        }
        if m.dlc > 8 && !m.fd {
            issues.push(Issue {
                severity: Severity::Warning,
                code: "FD",
                text: format!(
                    "报文 {} DLC={} 超过 8 字节但未标记为 CAN FD",
                    m.name, m.dlc
                ),
                message: Some(mi),
                signal: None,
            });
        }
        if m.fd {
            let valid = matches!(m.dlc, 0..=8 | 12 | 16 | 20 | 24 | 32 | 48 | 64);
            if !valid {
                issues.push(Issue {
                    severity: Severity::Warning,
                    code: "FD_DLC",
                    text: format!(
                        "报文 {} 为 CAN FD 但 DLC={} 不是标准 FD 长度 (0-8,12,16,20,24,32,48,64)",
                        m.name, m.dlc
                    ),
                    message: Some(mi),
                    signal: None,
                });
            }
        }

        let frame_bits = m.dlc as u32 * 8;
        let mut sig_names: HashMap<&str, usize> = HashMap::new();
        for (si, s) in m.signals.iter().enumerate() {
            if let Some(&first) = sig_names.get(s.name.as_str()) {
                issues.push(Issue {
                    severity: Severity::Warning,
                    code: "SIG_NAME",
                    text: format!(
                        "报文 {} 内信号重名: {}（与信号 #{} 同名）",
                        m.name,
                        s.name,
                        first + 1
                    ),
                    message: Some(mi),
                    signal: Some(si),
                });
            } else {
                sig_names.insert(s.name.as_str(), si);
            }
            if symbol_too_long(&s.name) {
                issues.push(Issue {
                    severity: Severity::Warning,
                    code: "SIG_SYMBOL",
                    text: format!(
                        "信号名过长（{} 字符，上限 {MAX_SYMBOL_LEN}）: {}.{}",
                        s.name.chars().count(),
                        m.name,
                        s.name
                    ),
                    message: Some(mi),
                    signal: Some(si),
                });
            }
            for r in &s.receivers {
                if r != "Vector__XXX" && !node_set.contains(r.as_str()) {
                    issues.push(Issue {
                        severity: Severity::Warning,
                        code: "SIG_RX",
                        text: format!(
                            "信号 {}.{} 的接收节点 {} 未在 BU_ 节点列表中定义",
                            m.name, s.name, r
                        ),
                        message: Some(mi),
                        signal: Some(si),
                    });
                }
            }
            let (raw_lo, raw_hi): (i128, i128) = if s.length == 0 || s.length > 64 {
                (0, -1)
            } else if s.signed {
                (
                    -(1i128 << (s.length - 1)),
                    (1i128 << (s.length - 1)) - 1,
                )
            } else {
                (0, (1i128 << s.length) - 1)
            };
            let mut seen_vals: HashSet<i64> = HashSet::new();
            let mut dup_vals = 0usize;
            for (v, desc) in &s.value_table {
                if symbol_too_long(desc) {
                    issues.push(Issue {
                        severity: Severity::Warning,
                        code: "VAL_SYMBOL",
                        text: format!(
                            "值描述名称过长（{} 字符，上限 {MAX_SYMBOL_LEN}）: {}.{} = {} \"{}\"",
                            desc.chars().count(),
                            m.name,
                            s.name,
                            v,
                            preview(desc, 40)
                        ),
                        message: Some(mi),
                        signal: Some(si),
                    });
                }
                if raw_lo <= raw_hi && ((*v as i128) < raw_lo || (*v as i128) > raw_hi) {
                    issues.push(Issue {
                        severity: Severity::Warning,
                        code: "VAL_RANGE",
                        text: format!(
                            "值描述取值越界: {}.{} = {} 超出信号原始范围 {}..{}（{} 位{}）",
                            m.name,
                            s.name,
                            v,
                            raw_lo,
                            raw_hi,
                            s.length,
                            if s.signed { "有符号" } else { "无符号" }
                        ),
                        message: Some(mi),
                        signal: Some(si),
                    });
                }
                if !seen_vals.insert(*v) {
                    dup_vals += 1;
                }
            }
            if dup_vals > 0 {
                issues.push(Issue {
                    severity: Severity::Warning,
                    code: "VAL_DUP",
                    text: format!(
                        "值描述存在重复原始值: {}.{}（{} 条重复）",
                        m.name, s.name, dup_vals
                    ),
                    message: Some(mi),
                    signal: Some(si),
                });
            }
            if s.length == 0 || s.length > 64 {
                issues.push(Issue {
                    severity: Severity::Error,
                    code: "SIG_LEN",
                    text: format!(
                        "信号 {}.{} 长度 {} 非法（应为 1..64）",
                        m.name, s.name, s.length
                    ),
                    message: Some(mi),
                    signal: Some(si),
                });
                continue;
            }
            let bits = signal_bit_positions(s);
            let max_bit = bits.iter().copied().max().unwrap_or(0);
            if frame_bits == 0 || max_bit >= frame_bits {
                issues.push(Issue {
                    severity: Severity::Error,
                    code: "SIG_RANGE",
                    text: format!(
                        "信号 {}.{} 超出报文长度: 占用 bit {}..{}，帧仅 {} bit (DLC={})",
                        m.name,
                        s.name,
                        bits.iter().copied().min().unwrap_or(0),
                        max_bit,
                        frame_bits,
                        m.dlc
                    ),
                    message: Some(mi),
                    signal: Some(si),
                });
            }
            if s.factor == 0.0 {
                issues.push(Issue {
                    severity: Severity::Warning,
                    code: "SIG_FACTOR",
                    text: format!("信号 {}.{} 系数 Factor 为 0", m.name, s.name),
                    message: Some(mi),
                    signal: Some(si),
                });
            }
            if s.min > s.max {
                issues.push(Issue {
                    severity: Severity::Warning,
                    code: "SIG_RANGE_VAL",
                    text: format!(
                        "信号 {}.{} 最小值 {} 大于最大值 {}",
                        m.name, s.name, s.min, s.max
                    ),
                    message: Some(mi),
                    signal: Some(si),
                });
            }
        }

        // Bit overlap check
        let mut bit_owners: HashMap<u32, Vec<usize>> = HashMap::new();
        for (si, s) in m.signals.iter().enumerate() {
            if s.length == 0 || s.length > 64 {
                continue;
            }
            for p in signal_bit_positions(s) {
                bit_owners.entry(p).or_default().push(si);
            }
        }
        let candidates = mux_candidates(m);
        let mut overlap_pairs: HashMap<(usize, usize), (u32, u32)> = HashMap::new();
        for (&bit, owners) in &bit_owners {
            if owners.len() < 2 {
                continue;
            }
            for a in 0..owners.len() {
                for b in (a + 1)..owners.len() {
                    let ia = owners[a];
                    let ib = owners[b];
                    let (lo, hi) = if ia < ib { (ia, ib) } else { (ib, ia) };
                    let sa = &m.signals[lo];
                    let sb = &m.signals[hi];
                    let conflict = candidates
                        .iter()
                        .any(|&cv| active_at(sa, cv) && active_at(sb, cv));
                    if conflict {
                        overlap_pairs
                            .entry((lo, hi))
                            .and_modify(|(cnt, first)| {
                                *cnt += 1;
                                if bit < *first {
                                    *first = bit;
                                }
                            })
                            .or_insert((1, bit));
                    }
                }
            }
        }
        let mut pairs: Vec<((usize, usize), (u32, u32))> = overlap_pairs.into_iter().collect();
        pairs.sort_by_key(|(k, _)| *k);
        for ((lo, hi), (cnt, first_bit)) in pairs {
            issues.push(Issue {
                severity: Severity::Error,
                code: "OVERLAP",
                text: format!(
                    "位重叠: {}.{} 与 {}.{} 重叠 {} 位（例如 bit {}）",
                    m.name,
                    m.signals[lo].name,
                    m.name,
                    m.signals[hi].name,
                    cnt,
                    first_bit
                ),
                message: Some(mi),
                signal: Some(hi),
            });
        }
    }

    // Duplicate node names
    let mut node_names: HashSet<&str> = HashSet::new();
    for n in &db.nodes {
        if !node_names.insert(n.name.as_str()) {
            issues.push(Issue {
                severity: Severity::Warning,
                code: "NODE",
                text: format!("节点名称重复: {}", n.name),
                message: None,
                signal: None,
            });
        }
        if symbol_too_long(&n.name) {
            issues.push(Issue {
                severity: Severity::Warning,
                code: "NODE_SYMBOL",
                text: format!(
                    "节点名过长（{} 字符，上限 {MAX_SYMBOL_LEN}）: {}",
                    n.name.chars().count(),
                    n.name
                ),
                message: None,
                signal: None,
            });
        }
    }

    issues.sort_by_key(|i| match i.severity {
        Severity::Error => 0,
        Severity::Warning => 1,
    });
    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn new_checks_fire() {
        let text = r#"VERSION ""

NS_ :

BS_:

BU_: ECU1 NodeWithAnExtremelyLongNameExceeding32Chars

BO_ 256 MsgA: 8 ECU1
 SG_ SigA : 0|8@1+ (1,0) [0|255] "" ECU1
 SG_ SignalNameThatIsDefinitelyLongerThanThirtyTwoChars : 8|8@1+ (1,0) [0|255] "" GhostNode

BO_ 257 MsgB: 8 ECU1
 SG_ SigB : 0|8@1+ (1,0) [0|255] "" ECU1

BA_DEF_ BO_ "GenMsgSendType" ENUM "FixedPeriodic","Event";
BA_ "GenMsgSendType" BO_ 257 0;
VAL_ 256 SigA 1 "Value description that is clearly longer than thirty two" 1 "dup" 300 "out of range";
"#;
        let db = Database::parse(Path::new("t.dbc"), text).unwrap();
        let issues = validate(&db);
        let codes: Vec<&str> = issues.iter().map(|i| i.code).collect();
        for code in [
            "BITRATE",
            "CYCLE",
            "SIG_SYMBOL",
            "SIG_RX",
            "NODE_SYMBOL",
            "VAL_SYMBOL",
            "VAL_RANGE",
            "VAL_DUP",
        ] {
            assert!(codes.contains(&code), "missing {code}: {codes:?}");
        }
        assert!(!codes.contains(&"DATA_BITRATE"));
    }
}
