use std::collections::HashMap;

use crate::log::{CanFrame, Frame};
use crate::project::CanTpConfig;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FcStatus {
    Cts,
    Wait,
    Overflow,
    Reserved(u8),
}

impl FcStatus {
    pub fn short(&self) -> String {
        match self {
            FcStatus::Cts => "CTS".into(),
            FcStatus::Wait => "WAIT".into(),
            FcStatus::Overflow => "OVFLW".into(),
            FcStatus::Reserved(n) => format!("FS{n}"),
        }
    }

    pub fn long(&self) -> String {
        match self {
            FcStatus::Cts => "继续发送 (CTS)".into(),
            FcStatus::Wait => "等待 (WAIT)".into(),
            FcStatus::Overflow => "溢出 (OVFLW)".into(),
            FcStatus::Reserved(n) => format!("保留 (FS={n})"),
        }
    }
}

pub fn stmin_text(raw: u8) -> String {
    if raw <= 0x7F {
        format!("{raw} ms")
    } else if (0xF1..=0xF9).contains(&raw) {
        format!("{} µs", (raw - 0xF0) as u32 * 100)
    } else {
        format!("保留 (0x{raw:02X})")
    }
}

#[derive(Clone, Debug)]
pub enum TpKind {
    SingleFrame { len: usize },
    FirstFrame { total_len: usize },
    ConsecutiveFrame { sn: u8 },
    FlowControl { fs: FcStatus, bs: u8, stmin_raw: u8 },
    Invalid(String),
}

impl TpKind {
    pub fn short(&self) -> String {
        match self {
            TpKind::SingleFrame { len } => format!("SF {len}"),
            TpKind::FirstFrame { total_len } => format!("FF {total_len}B"),
            TpKind::ConsecutiveFrame { sn } => format!("CF {sn}"),
            TpKind::FlowControl { fs, .. } => format!("FC {}", fs.short()),
            TpKind::Invalid(_) => "无效".into(),
        }
    }

    pub fn detail(&self) -> String {
        match self {
            TpKind::SingleFrame { len } => format!("单帧 (SF) · 长度 {len} 字节"),
            TpKind::FirstFrame { total_len } => {
                format!("首帧 (FF) · 总长度 {total_len} 字节")
            }
            TpKind::ConsecutiveFrame { sn } => format!("连续帧 (CF) · 序号 SN={sn}"),
            TpKind::FlowControl {
                fs,
                bs,
                stmin_raw,
            } => format!(
                "流控帧 (FC) · {} · BS={} · STmin={}",
                fs.long(),
                bs,
                stmin_text(*stmin_raw)
            ),
            TpKind::Invalid(reason) => format!("无法解析：{reason}"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct FrameTp {
    pub kind: TpKind,
    pub cfg_idx: usize,
    pub group_idx: usize,
    pub message_idx: Option<usize>,
    pub orphan: bool,
    pub note: Option<String>,
}

impl FrameTp {
    pub fn cell_label(&self) -> String {
        if self.orphan {
            "CF 孤立".into()
        } else {
            self.kind.short()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TpStatus {
    Complete,
    Incomplete,
    Failed,
}

impl TpStatus {
    pub fn label(&self) -> &'static str {
        match self {
            TpStatus::Complete => "完成",
            TpStatus::Incomplete => "未完成",
            TpStatus::Failed => "异常",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MsgDir {
    Request,
    Response,
}

impl MsgDir {
    fn flip(self) -> Self {
        match self {
            MsgDir::Request => MsgDir::Response,
            MsgDir::Response => MsgDir::Request,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            MsgDir::Request => "请求",
            MsgDir::Response => "响应",
        }
    }
}

#[derive(Clone, Debug)]
pub struct FcRecord {
    pub frame_idx: usize,
    pub ts: f64,
    pub fs: FcStatus,
    pub bs: u8,
    pub stmin_raw: u8,
    pub from_id: u32,
}

impl FcRecord {
    pub fn short(&self) -> String {
        format!(
            "{} BS={} ST={}",
            self.fs.short(),
            self.bs,
            stmin_text(self.stmin_raw)
        )
    }
}

#[derive(Clone, Debug)]
pub struct TpMessage {
    pub cfg_idx: usize,
    pub group_idx: usize,
    pub channel: u8,
    pub req_id: u32,
    pub resp_id: u32,
    pub extended: bool,
    pub dir: MsgDir,
    pub source_id: u32,
    pub functional: bool,
    pub start_ts: f64,
    pub end_ts: f64,
    pub declared_len: usize,
    pub payload: Vec<u8>,
    pub frames: Vec<usize>,
    pub fcs: Vec<FcRecord>,
    pub status: TpStatus,
    pub error: Option<String>,
    pub multi_frame: bool,
}

#[derive(Clone, Default)]
pub struct TpAnalysis {
    pub frames: HashMap<usize, FrameTp>,
    pub messages: Vec<TpMessage>,
}

impl TpAnalysis {
    pub fn has_config(&self) -> bool {
        !self.frames.is_empty() || !self.messages.is_empty()
    }
}

#[derive(Clone, Copy)]
struct Route {
    cfg: usize,
    group: usize,
    side: MsgDir,
    functional: bool,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct SideKey {
    cfg: usize,
    group: usize,
    side: MsgDir,
}

struct SideState {
    active: Option<Session>,
    last_msg: Option<usize>,
}

struct Session {
    msg: usize,
    expected_sn: u8,
}

enum ParsedPci {
    Single { len: usize, start: usize },
    First { total: usize, start: usize },
    Consec { sn: u8, start: usize },
    Flow {
        fs: FcStatus,
        bs: u8,
        stmin_raw: u8,
    },
}

fn parse_pci(f: &CanFrame) -> Result<ParsedPci, String> {
    let d = f.data.as_slice();
    if f.remote {
        return Err("远程帧不适用".into());
    }
    if d.is_empty() {
        return Err("空帧".into());
    }
    match d[0] >> 4 {
        0 => {
            let lo = (d[0] & 0x0F) as usize;
            let (len, start) = if lo == 0 {
                if d.len() < 2 {
                    return Err("CAN FD 单帧缺少长度字节".into());
                }
                let l = d[1] as usize;
                if l == 0 {
                    return Err("单帧长度为 0".into());
                }
                (l, 2)
            } else {
                (lo, 1)
            };
            if start + len > d.len() {
                return Err(format!(
                    "单帧声明长度 {len} 超过帧数据长度 {}",
                    d.len() - start
                ));
            }
            Ok(ParsedPci::Single { len, start })
        }
        1 => {
            if d.len() < 2 {
                return Err("首帧数据不足".into());
            }
            let (total, start) = if d[0] == 0x10 && d[1] == 0x00 {
                if !f.fd {
                    return Err("首帧总长度为 0".into());
                }
                if d.len() < 6 {
                    return Err("CAN FD 首帧长度字段不足".into());
                }
                let total = u32::from_be_bytes([d[2], d[3], d[4], d[5]]) as usize;
                (total, 6)
            } else {
                let lo = (d[0] & 0x0F) as usize;
                (((lo << 8) | d[1] as usize), 2)
            };
            if total == 0 {
                return Err("首帧总长度为 0".into());
            }
            Ok(ParsedPci::First { total, start })
        }
        2 => {
            if d.len() < 2 {
                return Err("连续帧缺少序号或数据".into());
            }
            Ok(ParsedPci::Consec {
                sn: d[0] & 0x0F,
                start: 1,
            })
        }
        3 => {
            if d.len() < 3 {
                return Err("流控帧数据不足（需 FS/BS/STmin）".into());
            }
            let fs = match d[0] & 0x0F {
                0 => FcStatus::Cts,
                1 => FcStatus::Wait,
                2 => FcStatus::Overflow,
                n => FcStatus::Reserved(n),
            };
            Ok(ParsedPci::Flow {
                fs,
                bs: d[1],
                stmin_raw: d[2],
            })
        }
        hi => Err(format!("未知 PCI 类型 0x{hi:X}")),
    }
}

fn close_msg(analysis: &mut TpAnalysis, mi: usize, status: TpStatus, err: Option<String>) {
    let m = &mut analysis.messages[mi];
    m.status = status;
    m.error = err;
}

/// Parse and reassemble ISO-TP frames for all enabled CAN-TP configurations.
pub fn analyze(frames: &[Frame], configs: &[CanTpConfig]) -> TpAnalysis {
    let mut analysis = TpAnalysis::default();
    let mut routes: HashMap<(u8, bool, u32), Vec<Route>> = HashMap::new();
    for (ci, cfg) in configs.iter().enumerate() {
        if !cfg.enabled {
            continue;
        }
        for (gi, g) in cfg.groups.iter().enumerate() {
            if g.req_id == 0 || g.resp_id == 0 {
                continue;
            }
            let add = |map: &mut HashMap<(u8, bool, u32), Vec<Route>>,
                       id: u32,
                       side: MsgDir,
                       functional: bool| {
                map.entry((cfg.channel, cfg.extended, id))
                    .or_default()
                    .push(Route {
                        cfg: ci,
                        group: gi,
                        side,
                        functional,
                    });
            };
            add(&mut routes, g.req_id, MsgDir::Request, false);
            add(&mut routes, g.resp_id, MsgDir::Response, false);
            if let Some(fid) = g.func_id {
                if fid != 0 {
                    add(&mut routes, fid, MsgDir::Request, true);
                }
            }
        }
    }
    if routes.is_empty() {
        return analysis;
    }

    let mut states: HashMap<SideKey, SideState> = HashMap::new();

    for (idx, frame) in frames.iter().enumerate() {
        let Frame::Can(f) = frame else { continue };
        let Some(list) = routes.get(&(f.channel, f.extended, f.id)) else {
            continue;
        };
        let Some(route) = list
            .iter()
            .find(|r| !r.functional)
            .copied()
            .or_else(|| list.first().copied())
        else {
            continue;
        };
        let cfg = &configs[route.cfg];
        let group = &cfg.groups[route.group];
        let key = SideKey {
            cfg: route.cfg,
            group: route.group,
            side: route.side,
        };
        let d = f.data.as_slice();
        let parsed = match parse_pci(f) {
            Ok(p) => p,
            Err(reason) => {
                analysis.frames.insert(
                    idx,
                    FrameTp {
                        kind: TpKind::Invalid(reason.clone()),
                        cfg_idx: route.cfg,
                        group_idx: route.group,
                        message_idx: None,
                        orphan: false,
                        note: Some(reason),
                    },
                );
                continue;
            }
        };

        match parsed {
            ParsedPci::Single { len, start } => {
                if let Some(sess) = states.get_mut(&key).and_then(|s| s.active.take()) {
                    close_msg(
                        &mut analysis,
                        sess.msg,
                        TpStatus::Failed,
                        Some("被新的单帧中断".into()),
                    );
                }
                let mi = analysis.messages.len();
                analysis.messages.push(TpMessage {
                    cfg_idx: route.cfg,
                    group_idx: route.group,
                    channel: f.channel,
                    req_id: group.req_id,
                    resp_id: group.resp_id,
                    extended: cfg.extended,
                    dir: route.side,
                    source_id: f.id,
                    functional: route.functional,
                    start_ts: f.ts,
                    end_ts: f.ts,
                    declared_len: len,
                    payload: d[start..start + len].to_vec(),
                    frames: vec![idx],
                    fcs: Vec::new(),
                    status: TpStatus::Complete,
                    error: None,
                    multi_frame: false,
                });
                let st = states.entry(key).or_insert(SideState {
                    active: None,
                    last_msg: None,
                });
                st.last_msg = Some(mi);
                analysis.frames.insert(
                    idx,
                    FrameTp {
                        kind: TpKind::SingleFrame { len },
                        cfg_idx: route.cfg,
                        group_idx: route.group,
                        message_idx: Some(mi),
                        orphan: false,
                        note: None,
                    },
                );
            }
            ParsedPci::First { total, start } => {
                if let Some(sess) = states.get_mut(&key).and_then(|s| s.active.take()) {
                    close_msg(
                        &mut analysis,
                        sess.msg,
                        TpStatus::Failed,
                        Some("被新的首帧中断".into()),
                    );
                }
                let seg = &d[start..];
                let take = seg.len().min(total);
                let mi = analysis.messages.len();
                let complete = take >= total;
                analysis.messages.push(TpMessage {
                    cfg_idx: route.cfg,
                    group_idx: route.group,
                    channel: f.channel,
                    req_id: group.req_id,
                    resp_id: group.resp_id,
                    extended: cfg.extended,
                    dir: route.side,
                    source_id: f.id,
                    functional: route.functional,
                    start_ts: f.ts,
                    end_ts: f.ts,
                    declared_len: total,
                    payload: seg[..take].to_vec(),
                    frames: vec![idx],
                    fcs: Vec::new(),
                    status: if complete {
                        TpStatus::Complete
                    } else {
                        TpStatus::Incomplete
                    },
                    error: None,
                    multi_frame: true,
                });
                let st = states.entry(key).or_insert(SideState {
                    active: None,
                    last_msg: None,
                });
                st.last_msg = Some(mi);
                st.active = if complete {
                    None
                } else {
                    Some(Session {
                        msg: mi,
                        expected_sn: 1,
                    })
                };
                analysis.frames.insert(
                    idx,
                    FrameTp {
                        kind: TpKind::FirstFrame { total_len: total },
                        cfg_idx: route.cfg,
                        group_idx: route.group,
                        message_idx: Some(mi),
                        orphan: false,
                        note: None,
                    },
                );
            }
            ParsedPci::Consec { sn, start } => {
                let active = states.get_mut(&key).and_then(|s| s.active.take());
                match active {
                    Some(sess) => {
                        let msg_idx = sess.msg;
                        if sn != sess.expected_sn {
                            let m = &mut analysis.messages[msg_idx];
                            m.frames.push(idx);
                            m.end_ts = f.ts;
                            let err = format!(
                                "序号不匹配：期望 {}，实际 {}（已收 {}/{} 字节）",
                                sess.expected_sn,
                                sn,
                                m.payload.len(),
                                m.declared_len
                            );
                            close_msg(&mut analysis, msg_idx, TpStatus::Failed, Some(err));
                            analysis.frames.insert(
                                idx,
                                FrameTp {
                                    kind: TpKind::ConsecutiveFrame { sn },
                                    cfg_idx: route.cfg,
                                    group_idx: route.group,
                                    message_idx: Some(msg_idx),
                                    orphan: false,
                                    note: Some("序号不匹配".into()),
                                },
                            );
                        } else {
                            let declared;
                            let mut remaining;
                            {
                                let m = &mut analysis.messages[msg_idx];
                                declared = m.declared_len;
                                remaining = declared.saturating_sub(m.payload.len());
                                let seg = &d[start..];
                                let take = seg.len().min(remaining);
                                m.payload.extend_from_slice(&seg[..take]);
                                remaining = declared.saturating_sub(m.payload.len());
                                m.frames.push(idx);
                                m.end_ts = f.ts;
                            }
                            let complete = remaining == 0;
                            if complete {
                                close_msg(&mut analysis, msg_idx, TpStatus::Complete, None);
                            } else {
                                let st = states.entry(key).or_insert(SideState {
                                    active: None,
                                    last_msg: None,
                                });
                                st.last_msg = Some(msg_idx);
                                st.active = Some(Session {
                                    msg: msg_idx,
                                    expected_sn: sn.wrapping_add(1) & 0x0F,
                                });
                            }
                            if complete {
                                if let Some(st) = states.get_mut(&key) {
                                    st.last_msg = Some(msg_idx);
                                    st.active = None;
                                }
                            }
                            analysis.frames.insert(
                                idx,
                                FrameTp {
                                    kind: TpKind::ConsecutiveFrame { sn },
                                    cfg_idx: route.cfg,
                                    group_idx: route.group,
                                    message_idx: Some(msg_idx),
                                    orphan: false,
                                    note: None,
                                },
                            );
                        }
                    }
                    None => {
                        analysis.frames.insert(
                            idx,
                            FrameTp {
                                kind: TpKind::ConsecutiveFrame { sn },
                                cfg_idx: route.cfg,
                                group_idx: route.group,
                                message_idx: None,
                                orphan: true,
                                note: Some("孤立的连续帧（无对应的首帧）".into()),
                            },
                        );
                    }
                }
            }
            ParsedPci::Flow {
                fs,
                bs,
                stmin_raw,
            } => {
                let opp_key = SideKey {
                    cfg: route.cfg,
                    group: route.group,
                    side: route.side.flip(),
                };
                let target = states.get_mut(&opp_key).and_then(|s| {
                    if let Some(sess) = &s.active {
                        Some((sess.msg, true))
                    } else {
                        s.last_msg.map(|m| (m, false))
                    }
                });
                let mut note = None;
                let mut message_idx = None;
                if let Some((mi, _active)) = target {
                    let rec = FcRecord {
                        frame_idx: idx,
                        ts: f.ts,
                        fs: fs.clone(),
                        bs,
                        stmin_raw,
                        from_id: f.id,
                    };
                    let m = &mut analysis.messages[mi];
                    m.fcs.push(rec);
                    if f.ts > m.end_ts {
                        m.end_ts = f.ts;
                    }
                    message_idx = Some(mi);
                } else {
                    note = Some("未匹配到对应方向的多帧传输".into());
                }
                analysis.frames.insert(
                    idx,
                    FrameTp {
                        kind: TpKind::FlowControl {
                            fs,
                            bs,
                            stmin_raw,
                        },
                        cfg_idx: route.cfg,
                        group_idx: route.group,
                        message_idx,
                        orphan: false,
                        note,
                    },
                );
            }
        }
    }

    for st in states.values() {
        if let Some(sess) = &st.active {
            let m = &analysis.messages[sess.msg];
            let err = format!(
                "日志结束前未收齐（已收 {}/{} 字节）",
                m.payload.len(),
                m.declared_len
            );
            close_msg(&mut analysis, sess.msg, TpStatus::Incomplete, Some(err));
        }
    }

    analysis
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log::CanData;
    use crate::project::CanTpIdGroup;

    fn cfg(extended: bool) -> CanTpConfig {
        CanTpConfig {
            enabled: true,
            name: "t".into(),
            channel: 1,
            extended,
            groups: vec![CanTpIdGroup {
                req_id: 0x7E0,
                resp_id: 0x7E8,
                func_id: Some(0x7DF),
            }],
        }
    }

    fn frame(ts: f64, id: u32, data: &[u8], fd: bool) -> Frame {
        Frame::Can(CanFrame {
            ts,
            channel: 1,
            id,
            extended: false,
            fd,
            brs: false,
            remote: false,
            dir_tx: None,
            data: CanData::from_slice(data),
        })
    }

    #[test]
    fn single_frame_classic_and_fd_escape() {
        let c = cfg(false);
        let frames = vec![
            frame(0.0, 0x7E0, &[0x03, 0x22, 0xF1, 0x90], false),
            frame(1.0, 0x7E8, &[0x00, 0x05, 0x62, 0xF1, 0x90, 0x01, 0x02], true),
        ];
        let a = analyze(&frames, &[c]);
        assert_eq!(a.messages.len(), 2);
        assert_eq!(a.messages[0].payload, vec![0x22, 0xF1, 0x90]);
        assert_eq!(a.messages[1].payload, vec![0x62, 0xF1, 0x90, 0x01, 0x02]);
        assert_eq!(a.messages[0].status, TpStatus::Complete);
        assert_eq!(
            a.frames.get(&1).map(|f| f.kind.short()).unwrap(),
            "SF 5"
        );
    }

    #[test]
    fn multi_frame_with_flow_control() {
        let c = cfg(false);
        // 10 byte response: FF(7E8) + FC(7E0) + CF1(7E8) + CF2(7E8)
        let frames = vec![
            frame(0.0, 0x7E8, &[0x10, 0x0A, 0x62, 0xF1, 0x90, 0x01, 0x02, 0x03], false),
            frame(0.1, 0x7E0, &[0x30, 0x08, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00], false),
            frame(0.2, 0x7E8, &[0x21, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A], false),
        ];
        let a = analyze(&frames, &[c]);
        assert_eq!(a.messages.len(), 1);
        let m = &a.messages[0];
        assert_eq!(m.dir, MsgDir::Response);
        assert_eq!(m.status, TpStatus::Complete);
        assert_eq!(m.payload, vec![0x62, 0xF1, 0x90, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07]);
        assert_eq!(m.frames, vec![0, 2]);
        assert_eq!(m.fcs.len(), 1);
        assert_eq!(m.fcs[0].fs, FcStatus::Cts);
        assert_eq!(m.fcs[0].bs, 8);
        assert_eq!(m.fcs[0].stmin_raw, 0x14);
        assert_eq!(a.frames.get(&1).unwrap().message_idx, Some(0));
        assert_eq!(a.frames.get(&1).unwrap().kind.short(), "FC CTS");
    }

    #[test]
    fn fd_first_frame_escape_and_flow_overflow() {
        let c = cfg(false);
        let mut ff = vec![0x10, 0x00, 0x00, 0x00, 0x00, 0x3C]; // 60 bytes (>4095 not needed but escape)
        ff.extend_from_slice(&[0xAA; 58]);
        let frames = vec![
            frame(0.0, 0x7E8, &ff, true),
            frame(0.1, 0x7E0, &[0x32, 0x00, 0xF1], false),
        ];
        let a = analyze(&frames, &[c]);
        assert_eq!(a.messages.len(), 1);
        let m = &a.messages[0];
        assert_eq!(m.declared_len, 60);
        assert_eq!(m.payload.len(), 58);
        assert_eq!(m.status, TpStatus::Incomplete);
        assert_eq!(m.fcs.len(), 1);
        assert_eq!(m.fcs[0].fs, FcStatus::Overflow);
        assert_eq!(stmin_text(0xF1), "100 µs");
    }

    #[test]
    fn sn_mismatch_orphan_and_interrupt() {
        let c = cfg(false);
        let frames = vec![
            // orphan CF
            frame(0.0, 0x7E8, &[0x21, 0x01, 0x02], false),
            // FF then wrong SN
            frame(0.1, 0x7E8, &[0x10, 0x10, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06], false),
            frame(0.2, 0x7E8, &[0x22, 0x07, 0x08, 0x09], false),
            // new FF interrupts previous session
            frame(0.3, 0x7E8, &[0x10, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16], false),
            frame(0.4, 0x7E8, &[0x10, 0x10, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26], false),
        ];
        let a = analyze(&frames, &[c]);
        assert_eq!(a.frames.get(&0).unwrap().orphan, true);
        assert_eq!(a.messages.len(), 3);
        assert_eq!(a.messages[0].status, TpStatus::Failed);
        assert!(a.messages[0].error.as_ref().unwrap().contains("序号不匹配"));
        assert_eq!(a.messages[1].status, TpStatus::Failed);
        assert!(a.messages[1].error.as_ref().unwrap().contains("中断"));
        assert_eq!(a.messages[2].status, TpStatus::Incomplete);
    }

    #[test]
    fn functional_addressing_and_disabled_config() {
        let mut c = cfg(false);
        let frames = vec![frame(0.0, 0x7DF, &[0x02, 0x3E, 0x00], false)];
        let a = analyze(&frames, &[c.clone()]);
        assert_eq!(a.messages.len(), 1);
        assert!(a.messages[0].functional);
        c.enabled = false;
        let a = analyze(&frames, &[c]);
        assert!(a.messages.is_empty());
    }
}
