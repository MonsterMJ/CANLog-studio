use std::collections::{BTreeMap, BTreeSet};

use canlog_core::dbc::{AttrDef, AttrVal, Database, Message, MuxType, Signal, ValueTable};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    Added,
    Removed,
    Modified,
}

impl Change {
    pub fn label(self) -> &'static str {
        match self {
            Change::Added => "+ 新增",
            Change::Removed => "- 删除",
            Change::Modified => "~ 修改",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub section: &'static str,
    pub change: Change,
    pub name: String,
    pub detail: String,
}

fn fmt_f(v: f64) -> String {
    if v == 0.0 {
        "0".into()
    } else if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

fn mux_str(m: &MuxType) -> String {
    match m {
        MuxType::None => "无".into(),
        MuxType::Multiplexor => "M 复用器".into(),
        MuxType::Multiplexed(v) => format!("m{v} 被复用"),
        MuxType::MultiplexedAndMultiplexor(v) => format!("m{v}M 复用器+被复用"),
    }
}

fn fmt_bool(v: bool) -> &'static str {
    if v {
        "是"
    } else {
        "否"
    }
}

fn attr_map(attrs: &[AttrVal]) -> BTreeMap<&str, &AttrVal> {
    attrs.iter().map(|a| (a.name.as_str(), a)).collect()
}

fn diff_attrs(a: &[AttrVal], b: &[AttrVal]) -> Vec<String> {
    let ma = attr_map(a);
    let mb = attr_map(b);
    let mut keys: BTreeSet<&str> = BTreeSet::new();
    keys.extend(ma.keys().copied());
    keys.extend(mb.keys().copied());
    let mut out = Vec::new();
    for k in keys {
        match (ma.get(k), mb.get(k)) {
            (None, Some(nv)) => out.push(format!("属性 {k} +{}", nv.value)),
            (Some(ov), None) => out.push(format!("属性 {k} -{}", ov.value)),
            (Some(ov), Some(nv)) => {
                if ov.value != nv.value || ov.quoted != nv.quoted {
                    out.push(format!("属性 {k}: {} → {}", ov.value, nv.value));
                }
            }
            (None, None) => {}
        }
    }
    out
}

fn signal_detail(s: &Signal) -> String {
    let mut parts = vec![
        format!("bit {}|{}", s.start_bit, s.length),
        if s.little_endian { "Intel" } else { "Motorola" }.into(),
        if s.signed { "有符号" } else { "无符号" }.into(),
        format!("因子 {}", fmt_f(s.factor)),
        format!("偏移 {}", fmt_f(s.offset)),
        format!("范围 [{}|{}]", fmt_f(s.min), fmt_f(s.max)),
    ];
    if !s.unit.is_empty() {
        parts.push(format!("单位 {}", s.unit));
    }
    if !s.receivers.is_empty() {
        parts.push(format!("接收 {}", s.receivers.join(",")));
    }
    if !matches!(s.mux, MuxType::None) {
        parts.push(mux_str(&s.mux));
    }
    parts.join(" · ")
}

fn compare_signal(a: &Signal, b: &Signal) -> Vec<String> {
    let mut out = Vec::new();
    if a.start_bit != b.start_bit {
        out.push(format!("起始位 {} → {}", a.start_bit, b.start_bit));
    }
    if a.length != b.length {
        out.push(format!("长度 {} → {}", a.length, b.length));
    }
    if a.little_endian != b.little_endian {
        out.push(format!(
            "字节序 {} → {}",
            if a.little_endian { "Intel" } else { "Motorola" },
            if b.little_endian { "Intel" } else { "Motorola" }
        ));
    }
    if a.signed != b.signed {
        out.push(format!(
            "符号 {} → {}",
            if a.signed { "有符号" } else { "无符号" },
            if b.signed { "有符号" } else { "无符号" }
        ));
    }
    if a.factor != b.factor {
        out.push(format!("因子 {} → {}", fmt_f(a.factor), fmt_f(b.factor)));
    }
    if a.offset != b.offset {
        out.push(format!("偏移 {} → {}", fmt_f(a.offset), fmt_f(b.offset)));
    }
    if a.min != b.min {
        out.push(format!("最小值 {} → {}", fmt_f(a.min), fmt_f(b.min)));
    }
    if a.max != b.max {
        out.push(format!("最大值 {} → {}", fmt_f(a.max), fmt_f(b.max)));
    }
    if a.unit != b.unit {
        out.push(format!("单位 \"{}\" → \"{}\"", a.unit, b.unit));
    }
    if a.mux != b.mux {
        out.push(format!("复用 {} → {}", mux_str(&a.mux), mux_str(&b.mux)));
    }
    if a.receivers != b.receivers {
        out.push(format!(
            "接收方 [{}] → [{}]",
            a.receivers.join(","),
            b.receivers.join(",")
        ));
    }
    if a.comment != b.comment {
        out.push(format!("注释 \"{}\" → \"{}\"", a.comment, b.comment));
    }
    if a.value_table != b.value_table {
        out.push(format!(
            "值表 {} 项 → {} 项",
            a.value_table.len(),
            b.value_table.len()
        ));
    }
    out.extend(diff_attrs(&a.attrs, &b.attrs));
    out
}

fn msg_key(m: &Message) -> (bool, u32) {
    (m.extended, m.id)
}

fn msg_label(m: &Message) -> String {
    format!(
        "{} 0x{:X}{}",
        m.name,
        m.id,
        if m.extended { " (扩展)" } else { "" }
    )
}

fn compare_message(a: &Message, b: &Message, out: &mut Vec<Entry>) {
    let mut detail = Vec::new();
    if a.name != b.name {
        detail.push(format!("名称 {} → {}", a.name, b.name));
    }
    if a.dlc != b.dlc {
        detail.push(format!("DLC {} → {}", a.dlc, b.dlc));
    }
    if a.fd != b.fd {
        detail.push(format!("CAN FD {} → {}", fmt_bool(a.fd), fmt_bool(b.fd)));
    }
    if a.sender != b.sender {
        detail.push(format!("发送者 {} → {}", a.sender, b.sender));
    }
    if a.comment != b.comment {
        detail.push(format!("注释 \"{}\" → \"{}\"", a.comment, b.comment));
    }
    detail.extend(diff_attrs(&a.attrs, &b.attrs));
    if !detail.is_empty() {
        out.push(Entry {
            section: "报文",
            change: Change::Modified,
            name: msg_label(b),
            detail: detail.join(" · "),
        });
    }

    let sa: BTreeMap<&str, &Signal> = a.signals.iter().map(|s| (s.name.as_str(), s)).collect();
    let sb: BTreeMap<&str, &Signal> = b.signals.iter().map(|s| (s.name.as_str(), s)).collect();
    let mut keys: BTreeSet<&str> = BTreeSet::new();
    keys.extend(sa.keys().copied());
    keys.extend(sb.keys().copied());
    for k in keys {
        match (sa.get(k), sb.get(k)) {
            (None, Some(ns)) => out.push(Entry {
                section: "信号",
                change: Change::Added,
                name: format!("{}.{}", b.name, ns.name),
                detail: signal_detail(ns),
            }),
            (Some(os), None) => out.push(Entry {
                section: "信号",
                change: Change::Removed,
                name: format!("{}.{}", a.name, os.name),
                detail: signal_detail(os),
            }),
            (Some(os), Some(ns)) => {
                let changes = compare_signal(os, ns);
                if !changes.is_empty() {
                    out.push(Entry {
                        section: "信号",
                        change: Change::Modified,
                        name: format!("{}.{}", b.name, ns.name),
                        detail: changes.join(" · "),
                    });
                }
            }
            (None, None) => {}
        }
    }
}

fn compare_attr_def(a: &AttrDef, b: &AttrDef, out: &mut Vec<Entry>) {
    let mut d = Vec::new();
    if a.object != b.object {
        d.push(format!(
            "作用域 {} → {}",
            if a.object.is_empty() { "网络" } else { &a.object },
            if b.object.is_empty() { "网络" } else { &b.object }
        ));
    }
    if a.value_type != b.value_type {
        d.push(format!("类型 {} → {}", a.value_type, b.value_type));
    }
    if a.min != b.min || a.max != b.max {
        d.push(format!("范围 [{}|{}] → [{}|{}]", a.min, a.max, b.min, b.max));
    }
    if a.enum_values != b.enum_values {
        d.push(format!(
            "枚举 [{}] → [{}]",
            a.enum_values.join(","),
            b.enum_values.join(",")
        ));
    }
    if a.default != b.default || a.default_quoted != b.default_quoted || a.has_default != b.has_default {
        d.push(format!("默认值 {} → {}", a.default, b.default));
    }
    if !d.is_empty() {
        out.push(Entry {
            section: "属性定义",
            change: Change::Modified,
            name: b.name.clone(),
            detail: d.join(" · "),
        });
    }
}

pub fn diff(a: &Database, b: &Database) -> Vec<Entry> {
    let mut out = Vec::new();

    if a.network_comment != b.network_comment {
        out.push(Entry {
            section: "网络",
            change: Change::Modified,
            name: "网络注释".into(),
            detail: format!("\"{}\" → \"{}\"", a.network_comment, b.network_comment),
        });
    }

    let ma: BTreeMap<(bool, u32), &Message> = a.messages.iter().map(|m| (msg_key(m), m)).collect();
    let mb: BTreeMap<(bool, u32), &Message> = b.messages.iter().map(|m| (msg_key(m), m)).collect();
    let mut mkeys: BTreeSet<(bool, u32)> = BTreeSet::new();
    mkeys.extend(ma.keys().copied());
    mkeys.extend(mb.keys().copied());
    for k in mkeys {
        match (ma.get(&k), mb.get(&k)) {
            (None, Some(nm)) => out.push(Entry {
                section: "报文",
                change: Change::Added,
                name: msg_label(nm),
                detail: format!(
                    "DLC={} 发送者={} 信号={} 个{}",
                    nm.dlc,
                    nm.sender,
                    nm.signals.len(),
                    if nm.fd { " CAN FD" } else { "" }
                ),
            }),
            (Some(om), None) => out.push(Entry {
                section: "报文",
                change: Change::Removed,
                name: msg_label(om),
                detail: format!("DLC={} 发送者={} 信号={} 个", om.dlc, om.sender, om.signals.len()),
            }),
            (Some(om), Some(nm)) => compare_message(om, nm, &mut out),
            (None, None) => {}
        }
    }

    let na: BTreeMap<&str, &canlog_core::dbc::Node> =
        a.nodes.iter().map(|n| (n.name.as_str(), n)).collect();
    let nb: BTreeMap<&str, &canlog_core::dbc::Node> =
        b.nodes.iter().map(|n| (n.name.as_str(), n)).collect();
    let mut nkeys: BTreeSet<&str> = BTreeSet::new();
    nkeys.extend(na.keys().copied());
    nkeys.extend(nb.keys().copied());
    for k in nkeys {
        match (na.get(k), nb.get(k)) {
            (None, Some(nn)) => out.push(Entry {
                section: "节点",
                change: Change::Added,
                name: nn.name.clone(),
                detail: if nn.comment.is_empty() {
                    "新增节点".into()
                } else {
                    nn.comment.clone()
                },
            }),
            (Some(on), None) => out.push(Entry {
                section: "节点",
                change: Change::Removed,
                name: on.name.clone(),
                detail: if on.comment.is_empty() {
                    "删除节点".into()
                } else {
                    on.comment.clone()
                },
            }),
            (Some(on), Some(nn)) => {
                let mut d = Vec::new();
                if on.comment != nn.comment {
                    d.push(format!("注释 \"{}\" → \"{}\"", on.comment, nn.comment));
                }
                d.extend(diff_attrs(&on.attrs, &nn.attrs));
                if !d.is_empty() {
                    out.push(Entry {
                        section: "节点",
                        change: Change::Modified,
                        name: nn.name.clone(),
                        detail: d.join(" · "),
                    });
                }
            }
            (None, None) => {}
        }
    }

    let aa: BTreeMap<&str, &AttrDef> = a.attr_defs.iter().map(|d| (d.name.as_str(), d)).collect();
    let ab: BTreeMap<&str, &AttrDef> = b.attr_defs.iter().map(|d| (d.name.as_str(), d)).collect();
    let mut akeys: BTreeSet<&str> = BTreeSet::new();
    akeys.extend(aa.keys().copied());
    akeys.extend(ab.keys().copied());
    for k in akeys {
        match (aa.get(k), ab.get(k)) {
            (None, Some(nd)) => out.push(Entry {
                section: "属性定义",
                change: Change::Added,
                name: nd.name.clone(),
                detail: format!(
                    "作用域 {} · 类型 {}",
                    if nd.object.is_empty() { "网络" } else { &nd.object },
                    nd.value_type
                ),
            }),
            (Some(od), None) => out.push(Entry {
                section: "属性定义",
                change: Change::Removed,
                name: od.name.clone(),
                detail: format!(
                    "作用域 {} · 类型 {}",
                    if od.object.is_empty() { "网络" } else { &od.object },
                    od.value_type
                ),
            }),
            (Some(od), Some(nd)) => compare_attr_def(od, nd, &mut out),
            (None, None) => {}
        }
    }

    let va: BTreeMap<&str, &ValueTable> = a.value_tables.iter().map(|v| (v.name.as_str(), v)).collect();
    let vb: BTreeMap<&str, &ValueTable> = b.value_tables.iter().map(|v| (v.name.as_str(), v)).collect();
    let mut vkeys: BTreeSet<&str> = BTreeSet::new();
    vkeys.extend(va.keys().copied());
    vkeys.extend(vb.keys().copied());
    for k in vkeys {
        match (va.get(k), vb.get(k)) {
            (None, Some(nv)) => out.push(Entry {
                section: "值表",
                change: Change::Added,
                name: nv.name.clone(),
                detail: format!("{} 项", nv.entries.len()),
            }),
            (Some(ov), None) => out.push(Entry {
                section: "值表",
                change: Change::Removed,
                name: ov.name.clone(),
                detail: format!("{} 项", ov.entries.len()),
            }),
            (Some(ov), Some(nv)) => {
                if ov.entries != nv.entries {
                    out.push(Entry {
                        section: "值表",
                        change: Change::Modified,
                        name: nv.name.clone(),
                        detail: format!(
                            "条目 {} 项 → {} 项",
                            ov.entries.len(),
                            nv.entries.len()
                        ),
                    });
                }
            }
            (None, None) => {}
        }
    }

    out
}
