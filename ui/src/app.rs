use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Layout, Margin, RichText, Sense, Stroke,
};
use egui_extras::{Column, TableBuilder};
use serde::{Deserialize, Serialize};

use canlog_core::busload;
use canlog_core::cantp::{self, FcStatus, MsgDir, TpAnalysis, TpKind, TpStatus};
use canlog_core::dbc::{extract_raw, Database, DecodedSignal, Message, MuxType};
use canlog_core::log::convert::{ConvertFormat, ConvertReport};
use canlog_core::log::pcap::EthInfo;
use canlog_core::log::{self, CanFrame, Frame};
use canlog_core::project::{BusConfig, BusKind, CanTpConfig, CanTpIdGroup, Project};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum UiTheme {
    #[default]
    Dark,
    Light,
}

const APP_VERSION: &str = "1.0.0";
const APP_AUTHOR: &str = "Monster_MeiJiang";
const APP_LICENSE: &str = "MIT License";
const APP_REPO_URL: &str = "https://github.com/MonsterMJ/CANLog-studio.git";

static LIGHT_THEME: AtomicBool = AtomicBool::new(false);

fn is_light_theme() -> bool {
    LIGHT_THEME.load(Ordering::Relaxed)
}

fn set_theme_mode(theme: UiTheme) {
    LIGHT_THEME.store(theme == UiTheme::Light, Ordering::Relaxed);
}

#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    panel_bg: Color32,
    header_bg: Color32,
    card_bg: Color32,
    border: Color32,
    accent: Color32,
    weak: Color32,
    ok_green: Color32,
    warn: Color32,
    err_red: Color32,
    text: Color32,
    dim: Color32,
    row_odd: Color32,
    row_hover: Color32,
    row_sel: Color32,
    graph_bg: Color32,
    graph_palette: [Color32; 10],
    channel_palette: [Color32; 8],
    input_bg: Color32,
    faint_bg: Color32,
    window_border: Color32,
    widget_hover_bg: Color32,
    widget_hover_stroke: Color32,
    widget_active_bg: Color32,
    widget_open_bg: Color32,
    widget_border: Color32,
    widget_bg: Color32,
    input_border: Color32,
    noninteractive_stroke: Color32,
    selection_bg: Color32,
    selection_text: Color32,
    hint: Color32,
    header_text: Color32,
    detail_bg: Color32,
    signal_name: Color32,
    detail_soft: Color32,
    eth_header: Color32,
    graph_grid: Color32,
    graph_axis_text: Color32,
    cursor_b: Color32,
    hover_cursor: Color32,
    readout_bg: Color32,
    legend_bg: Color32,
    legend_hover_bg: Color32,
    legend_text: Color32,
    tx_text: Color32,
    rx_text: Color32,
    fd_text: Color32,
    classic_text: Color32,
    eth_text: Color32,
    channel_name_text: Color32,
    data_text: Color32,
    info_text: Color32,
    addr_text: Color32,
    eth_meta_text: Color32,
}

const DARK_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(24, 26, 32),
    panel_bg: Color32::from_rgb(33, 36, 44),
    header_bg: Color32::from_rgb(39, 43, 53),
    card_bg: Color32::from_rgb(41, 45, 56),
    border: Color32::from_rgb(54, 60, 74),
    accent: Color32::from_rgb(64, 156, 255),
    weak: Color32::from_rgb(150, 158, 172),
    ok_green: Color32::from_rgb(120, 210, 150),
    warn: Color32::from_rgb(255, 200, 90),
    err_red: Color32::from_rgb(240, 100, 100),
    text: Color32::from_rgb(214, 219, 228),
    dim: Color32::from_rgb(146, 154, 168),
    row_odd: Color32::from_rgb(29, 32, 39),
    row_hover: Color32::from_rgb(42, 46, 58),
    row_sel: Color32::from_rgb(33, 58, 94),
    graph_bg: Color32::from_rgb(17, 19, 24),
    graph_palette: [
        Color32::from_rgb(255, 205, 86),
        Color32::from_rgb(80, 220, 220),
        Color32::from_rgb(255, 110, 120),
        Color32::from_rgb(120, 220, 130),
        Color32::from_rgb(160, 150, 255),
        Color32::from_rgb(255, 150, 200),
        Color32::from_rgb(110, 170, 255),
        Color32::from_rgb(190, 220, 100),
        Color32::from_rgb(255, 160, 80),
        Color32::from_rgb(100, 200, 170),
    ],
    channel_palette: [
        Color32::from_rgb(99, 169, 255),
        Color32::from_rgb(76, 201, 166),
        Color32::from_rgb(255, 178, 90),
        Color32::from_rgb(199, 146, 255),
        Color32::from_rgb(255, 120, 140),
        Color32::from_rgb(130, 214, 120),
        Color32::from_rgb(255, 214, 102),
        Color32::from_rgb(120, 205, 235),
    ],
    input_bg: Color32::from_rgb(20, 22, 28),
    faint_bg: Color32::from_rgb(38, 41, 50),
    window_border: Color32::from_rgb(52, 57, 70),
    widget_hover_bg: Color32::from_rgb(50, 56, 72),
    widget_hover_stroke: Color32::from_rgb(80, 90, 112),
    widget_active_bg: Color32::from_rgb(40, 82, 145),
    widget_open_bg: Color32::from_rgb(46, 52, 66),
    widget_border: Color32::from_rgb(56, 62, 78),
    widget_bg: Color32::from_rgb(43, 47, 58),
    input_border: Color32::from_rgb(52, 58, 72),
    noninteractive_stroke: Color32::from_rgb(48, 52, 64),
    selection_bg: Color32::from_rgb(40, 82, 145),
    selection_text: Color32::from_rgb(64, 156, 255),
    hint: Color32::from_rgb(90, 98, 114),
    header_text: Color32::from_rgb(198, 204, 216),
    detail_bg: Color32::from_rgb(16, 20, 26),
    signal_name: Color32::from_rgb(120, 190, 255),
    detail_soft: Color32::from_rgb(166, 186, 206),
    eth_header: Color32::from_rgb(196, 150, 255),
    graph_grid: Color32::from_rgb(40, 44, 54),
    graph_axis_text: Color32::from_rgb(170, 177, 190),
    cursor_b: Color32::from_rgb(110, 200, 255),
    hover_cursor: Color32::from_rgb(130, 130, 130),
    readout_bg: Color32::from_rgb(18, 21, 28),
    legend_bg: Color32::from_rgba_premultiplied(13, 15, 19, 200),
    legend_hover_bg: Color32::from_rgba_premultiplied(41, 48, 63, 235),
    legend_text: Color32::from_rgb(214, 214, 214),
    tx_text: Color32::from_rgb(255, 130, 130),
    rx_text: Color32::from_rgb(150, 200, 240),
    fd_text: Color32::from_rgb(110, 185, 255),
    classic_text: Color32::from_rgb(170, 178, 192),
    eth_text: Color32::from_rgb(196, 150, 255),
    channel_name_text: Color32::from_rgb(170, 205, 240),
    data_text: Color32::from_rgb(205, 211, 222),
    info_text: Color32::from_rgb(166, 186, 206),
    addr_text: Color32::from_rgb(190, 205, 225),
    eth_meta_text: Color32::from_rgb(178, 190, 208),
};

const LIGHT_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(243, 245, 249),
    panel_bg: Color32::from_rgb(250, 251, 253),
    header_bg: Color32::from_rgb(232, 236, 243),
    card_bg: Color32::from_rgb(255, 255, 255),
    border: Color32::from_rgb(205, 212, 224),
    accent: Color32::from_rgb(37, 99, 235),
    weak: Color32::from_rgb(98, 108, 124),
    ok_green: Color32::from_rgb(22, 140, 82),
    warn: Color32::from_rgb(176, 108, 9),
    err_red: Color32::from_rgb(207, 52, 52),
    text: Color32::from_rgb(30, 35, 45),
    dim: Color32::from_rgb(95, 105, 122),
    row_odd: Color32::from_rgb(249, 251, 254),
    row_hover: Color32::from_rgb(228, 237, 250),
    row_sel: Color32::from_rgb(206, 226, 252),
    graph_bg: Color32::from_rgb(255, 255, 255),
    graph_palette: [
        Color32::from_rgb(217, 119, 6),
        Color32::from_rgb(8, 145, 178),
        Color32::from_rgb(220, 38, 38),
        Color32::from_rgb(22, 163, 74),
        Color32::from_rgb(124, 58, 237),
        Color32::from_rgb(219, 39, 119),
        Color32::from_rgb(37, 99, 235),
        Color32::from_rgb(101, 163, 13),
        Color32::from_rgb(234, 88, 12),
        Color32::from_rgb(13, 148, 136),
    ],
    channel_palette: [
        Color32::from_rgb(37, 110, 235),
        Color32::from_rgb(13, 148, 136),
        Color32::from_rgb(196, 113, 14),
        Color32::from_rgb(124, 58, 237),
        Color32::from_rgb(216, 52, 96),
        Color32::from_rgb(31, 145, 74),
        Color32::from_rgb(170, 122, 0),
        Color32::from_rgb(0, 132, 168),
    ],
    input_bg: Color32::from_rgb(255, 255, 255),
    faint_bg: Color32::from_rgb(236, 240, 246),
    window_border: Color32::from_rgb(200, 208, 220),
    widget_hover_bg: Color32::from_rgb(230, 237, 247),
    widget_hover_stroke: Color32::from_rgb(148, 162, 184),
    widget_active_bg: Color32::from_rgb(211, 227, 252),
    widget_open_bg: Color32::from_rgb(236, 241, 248),
    widget_border: Color32::from_rgb(198, 206, 219),
    widget_bg: Color32::from_rgb(234, 238, 245),
    input_border: Color32::from_rgb(214, 221, 232),
    noninteractive_stroke: Color32::from_rgb(214, 221, 232),
    selection_bg: Color32::from_rgb(199, 220, 252),
    selection_text: Color32::from_rgb(18, 52, 120),
    hint: Color32::from_rgb(125, 134, 150),
    header_text: Color32::from_rgb(52, 61, 76),
    detail_bg: Color32::from_rgb(237, 241, 247),
    signal_name: Color32::from_rgb(29, 95, 200),
    detail_soft: Color32::from_rgb(84, 97, 117),
    eth_header: Color32::from_rgb(113, 55, 190),
    graph_grid: Color32::from_rgb(225, 230, 238),
    graph_axis_text: Color32::from_rgb(78, 88, 104),
    cursor_b: Color32::from_rgb(3, 126, 196),
    hover_cursor: Color32::from_rgb(150, 160, 175),
    readout_bg: Color32::from_rgb(255, 255, 255),
    legend_bg: Color32::from_rgba_premultiplied(225, 225, 225, 225),
    legend_hover_bg: Color32::from_rgba_premultiplied(213, 219, 230, 240),
    legend_text: Color32::from_rgb(34, 41, 53),
    tx_text: Color32::from_rgb(200, 48, 48),
    rx_text: Color32::from_rgb(36, 104, 178),
    fd_text: Color32::from_rgb(29, 104, 200),
    classic_text: Color32::from_rgb(82, 92, 106),
    eth_text: Color32::from_rgb(113, 55, 190),
    channel_name_text: Color32::from_rgb(36, 96, 160),
    data_text: Color32::from_rgb(38, 46, 58),
    info_text: Color32::from_rgb(84, 97, 117),
    addr_text: Color32::from_rgb(52, 72, 98),
    eth_meta_text: Color32::from_rgb(68, 82, 100),
};

fn pal() -> &'static Palette {
    if is_light_theme() {
        &LIGHT_PALETTE
    } else {
        &DARK_PALETTE
    }
}

fn bg() -> Color32 { pal().bg }
fn panel_bg() -> Color32 { pal().panel_bg }
fn header_bg() -> Color32 { pal().header_bg }
fn card_bg() -> Color32 { pal().card_bg }
fn border() -> Color32 { pal().border }
fn accent() -> Color32 { pal().accent }
fn weak() -> Color32 { pal().weak }
fn ok_green() -> Color32 { pal().ok_green }
fn warn() -> Color32 { pal().warn }
fn err_red() -> Color32 { pal().err_red }
fn fg() -> Color32 { pal().text }
fn dim() -> Color32 { pal().dim }
fn row_odd() -> Color32 { pal().row_odd }
fn row_hover() -> Color32 { pal().row_hover }
fn row_sel() -> Color32 { pal().row_sel }
fn graph_bg() -> Color32 { pal().graph_bg }
fn graph_palette() -> [Color32; 10] { pal().graph_palette }

const TRACE_ROW_H: f32 = 22.0;
const TRACE_HDR_H: f32 = 28.0;
const TRACE_VIRTUAL_HEIGHT_THRESHOLD: f64 = 8_000_000.0;
const TRACE_AUTO_WINDOW_ROWS_DEFAULT: usize = 500_000;
const TRACE_WINDOW_EPS: f64 = 1e-6;

fn fmt_count(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn channel_color(ch: u8) -> Color32 {
    let palette = pal().channel_palette;
    let i = (ch.max(1) as usize - 1) % palette.len();
    palette[i]
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DisplayMode {
    Sequential,
    Fixed,
}

#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SignalKey {
    pub channel: u8,
    pub msg_id: u32,
    pub extended: bool,
    pub msg_name: String,
    pub sig_name: String,
}

pub struct SignalInfo {
    pub key: SignalKey,
    pub unit: String,
    pub bus_name: String,
    pub sig_comment: String,
}

pub struct LoadSourceMeta {
    pub path: PathBuf,
    pub format: &'static str,
    pub warnings: Vec<String>,
    pub frame_count: usize,
    pub total_can: usize,
    pub total_eth: usize,
    pub total_err: usize,
    /// 该日志源在合并时间轴上的起止（秒）
    pub start: f64,
    pub end: f64,
    /// 日志源自身记录的绝对时间起点（相对时间日志为 None）
    pub unix_start: Option<f64>,
    pub relative: bool,
}

pub struct LoadedLog {
    pub path: PathBuf,
    pub format: &'static str,
    pub frames: Vec<Frame>,
    /// 与 frames 一一对应的日志源序号（sources 下标）
    pub frame_source: Vec<u16>,
    pub sources: Vec<LoadSourceMeta>,
    pub warnings: Vec<String>,
    pub t0: f64,
    pub base_unix: Option<f64>,
    pub t_end: f64,
    pub stat_rows: Vec<StatRow>,
    pub channel_stats: Vec<ChannelStat>,
    pub total_can: usize,
    pub total_eth: usize,
    pub total_err: usize,
    pub channel_counts: HashMap<u8, usize>,
    pub stats_ready: bool,
}

impl LoadedLog {
    pub fn first_source_name(&self) -> String {
        self.sources
            .first()
            .and_then(|s| s.path.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .or_else(|| {
                self.path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
            })
            .unwrap_or_else(|| "日志".to_string())
    }

    pub fn display_name(&self) -> String {
        match self.sources.as_slice() {
            [] => self.first_source_name(),
            [one] => one
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            many => format!(
                "{} 等 {} 个日志",
                many[0]
                    .path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy(),
                many.len()
            ),
        }
    }
}

fn short_log_name(name: &str, max_chars: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= max_chars || max_chars < 5 {
        return name.to_string();
    }
    let head = max_chars / 2 - 1;
    let tail = max_chars - 1 - head;
    let mut out = String::new();
    out.extend(&chars[..head]);
    out.push('…');
    out.extend(&chars[chars.len() - tail..]);
    out
}

pub struct StatRow {
    pub channel: u8,
    pub bus_name: String,
    pub id_label: String,
    pub msg_name: String,
    pub count: usize,
    pub rate: f64,
    pub avg_dlc: f64,
    /// Share of the channel bitrate spent on this ID (%), None when bitrate is unknown.
    pub load_pct: Option<f64>,
}

pub struct ChannelStat {
    pub channel: u8,
    pub bus_name: String,
    pub kind_label: String,
    pub frames: usize,
    pub bitrate_label: String,
    pub load_pct: Option<f64>,
    pub approx: bool,
    pub tooltip: String,
}

#[derive(Clone)]
struct ColCand {
    value: String,
    label: String,
    count: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum TraceCol {
    Time,
    Channel,
    ChannelName,
    Dir,
    Kind,
    Id,
    Name,
    Len,
    Data,
    Tp,
    Info,
    SrcMac,
    DstMac,
    Vlan,
    EtherType,
    SrcIp,
    DstIp,
    Protocol,
    SrcPort,
    DstPort,
}

const TRACE_COL_COUNT: usize = 20;

const TRACE_COLS: [TraceCol; TRACE_COL_COUNT] = [
    TraceCol::Time,
    TraceCol::Channel,
    TraceCol::ChannelName,
    TraceCol::Dir,
    TraceCol::Kind,
    TraceCol::Id,
    TraceCol::Name,
    TraceCol::Len,
    TraceCol::Data,
    TraceCol::Tp,
    TraceCol::Info,
    TraceCol::SrcMac,
    TraceCol::DstMac,
    TraceCol::Vlan,
    TraceCol::EtherType,
    TraceCol::SrcIp,
    TraceCol::DstIp,
    TraceCol::Protocol,
    TraceCol::SrcPort,
    TraceCol::DstPort,
];

impl TraceCol {
    fn title(self) -> &'static str {
        match self {
            TraceCol::Time => "时间(s)",
            TraceCol::Channel => "CH",
            TraceCol::ChannelName => "通道名称",
            TraceCol::Dir => "方向",
            TraceCol::Kind => "类型",
            TraceCol::Id => "ID",
            TraceCol::Name => "报文名",
            TraceCol::Len => "DLC/长度",
            TraceCol::Data => "数据",
            TraceCol::Tp => "TP",
            TraceCol::Info => "信号摘要",
            TraceCol::SrcMac => "源MAC",
            TraceCol::DstMac => "目的MAC",
            TraceCol::Vlan => "VLAN",
            TraceCol::EtherType => "EtherType",
            TraceCol::SrcIp => "源IP",
            TraceCol::DstIp => "目的IP",
            TraceCol::Protocol => "协议",
            TraceCol::SrcPort => "源端口",
            TraceCol::DstPort => "目的端口",
        }
    }

    fn key(self) -> &'static str {
        match self {
            TraceCol::Time => "time",
            TraceCol::Channel => "channel",
            TraceCol::ChannelName => "channel_name",
            TraceCol::Dir => "dir",
            TraceCol::Kind => "kind",
            TraceCol::Id => "id",
            TraceCol::Name => "name",
            TraceCol::Len => "len",
            TraceCol::Data => "data",
            TraceCol::Tp => "tp",
            TraceCol::Info => "info",
            TraceCol::SrcMac => "src_mac",
            TraceCol::DstMac => "dst_mac",
            TraceCol::Vlan => "vlan",
            TraceCol::EtherType => "ethertype",
            TraceCol::SrcIp => "src_ip",
            TraceCol::DstIp => "dst_ip",
            TraceCol::Protocol => "protocol",
            TraceCol::SrcPort => "src_port",
            TraceCol::DstPort => "dst_port",
        }
    }

    fn width(self) -> f32 {
        match self {
            TraceCol::Time => 96.0,
            TraceCol::Channel => 42.0,
            TraceCol::ChannelName => 74.0,
            TraceCol::Dir => 52.0,
            TraceCol::Kind => 56.0,
            TraceCol::Id => 84.0,
            TraceCol::Name => 115.0,
            TraceCol::Len => 66.0,
            TraceCol::Data => 320.0,
            TraceCol::Tp => 84.0,
            TraceCol::Info => 280.0,
            TraceCol::SrcMac => 150.0,
            TraceCol::DstMac => 150.0,
            TraceCol::Vlan => 40.0,
            TraceCol::EtherType => 104.0,
            TraceCol::SrcIp => 128.0,
            TraceCol::DstIp => 128.0,
            TraceCol::Protocol => 60.0,
            TraceCol::SrcPort => 56.0,
            TraceCol::DstPort => 56.0,
        }
    }

    fn is_eth_only(self) -> bool {
        matches!(
            self,
            TraceCol::SrcMac
                | TraceCol::DstMac
                | TraceCol::Vlan
                | TraceCol::EtherType
                | TraceCol::SrcIp
                | TraceCol::DstIp
                | TraceCol::Protocol
                | TraceCol::SrcPort
                | TraceCol::DstPort
        )
    }

    fn visible(self, c: &TraceColumns) -> bool {
        match self {
            TraceCol::Time => c.time,
            TraceCol::Channel => c.channel,
            TraceCol::ChannelName => c.channel_name,
            TraceCol::Dir => c.dir,
            TraceCol::Kind => c.kind,
            TraceCol::Id => c.id,
            TraceCol::Name => c.name,
            TraceCol::Len => c.len,
            TraceCol::Data => c.data,
            TraceCol::Tp => c.tp,
            TraceCol::Info => c.info,
            TraceCol::SrcMac => c.src_mac,
            TraceCol::DstMac => c.dst_mac,
            TraceCol::Vlan => c.vlan,
            TraceCol::EtherType => c.ethertype,
            TraceCol::SrcIp => c.src_ip,
            TraceCol::DstIp => c.dst_ip,
            TraceCol::Protocol => c.protocol,
            TraceCol::SrcPort => c.src_port,
            TraceCol::DstPort => c.dst_port,
        }
    }

    fn set_visible(self, c: &mut TraceColumns, on: bool) {
        match self {
            TraceCol::Time => c.time = on,
            TraceCol::Channel => c.channel = on,
            TraceCol::ChannelName => c.channel_name = on,
            TraceCol::Dir => c.dir = on,
            TraceCol::Kind => c.kind = on,
            TraceCol::Id => c.id = on,
            TraceCol::Name => c.name = on,
            TraceCol::Len => c.len = on,
            TraceCol::Data => c.data = on,
            TraceCol::Tp => c.tp = on,
            TraceCol::Info => c.info = on,
            TraceCol::SrcMac => c.src_mac = on,
            TraceCol::DstMac => c.dst_mac = on,
            TraceCol::Vlan => c.vlan = on,
            TraceCol::EtherType => c.ethertype = on,
            TraceCol::SrcIp => c.src_ip = on,
            TraceCol::DstIp => c.dst_ip = on,
            TraceCol::Protocol => c.protocol = on,
            TraceCol::SrcPort => c.src_port = on,
            TraceCol::DstPort => c.dst_port = on,
        }
    }

    fn idx(self) -> usize {
        match self {
            TraceCol::Time => 0,
            TraceCol::Channel => 1,
            TraceCol::ChannelName => 2,
            TraceCol::Dir => 3,
            TraceCol::Kind => 4,
            TraceCol::Id => 5,
            TraceCol::Name => 6,
            TraceCol::Len => 7,
            TraceCol::Data => 9,
            TraceCol::Tp => 8,
            TraceCol::Info => 10,
            TraceCol::SrcMac => 11,
            TraceCol::DstMac => 12,
            TraceCol::Vlan => 13,
            TraceCol::EtherType => 14,
            TraceCol::SrcIp => 15,
            TraceCol::DstIp => 16,
            TraceCol::Protocol => 17,
            TraceCol::SrcPort => 18,
            TraceCol::DstPort => 19,
        }
    }
}

const DEFAULT_TRACE_DETAIL_H: f32 = 190.0;
const TRACE_DETAIL_MIN_H: f32 = 70.0;
const TRACE_DETAIL_TABLE_MIN_H: f32 = 90.0;
const TRACE_DETAIL_BAR_H: f32 = 11.0;

const DEFAULT_TRACE_WIDTHS: [f32; TRACE_COL_COUNT] = [
    96.0, 42.0, 74.0, 52.0, 56.0, 84.0, 115.0, 66.0, 320.0, 84.0, 280.0, 150.0, 150.0, 40.0,
    104.0, 128.0, 128.0, 60.0, 56.0, 56.0,
];

#[derive(Clone)]
struct TraceColumns {
    time: bool,
    channel: bool,
    channel_name: bool,
    dir: bool,
    kind: bool,
    id: bool,
    name: bool,
    len: bool,
    data: bool,
    tp: bool,
    info: bool,
    src_mac: bool,
    dst_mac: bool,
    vlan: bool,
    ethertype: bool,
    src_ip: bool,
    dst_ip: bool,
    protocol: bool,
    src_port: bool,
    dst_port: bool,
}

impl Default for TraceColumns {
    fn default() -> Self {
        Self {
            time: true,
            channel: true,
            channel_name: true,
            dir: true,
            kind: true,
            id: true,
            name: true,
            len: true,
            data: true,
            tp: true,
            info: false,
            src_mac: false,
            dst_mac: false,
            vlan: false,
            ethertype: false,
            src_ip: false,
            dst_ip: false,
            protocol: false,
            src_port: false,
            dst_port: false,
        }
    }
}

#[derive(Clone, Default)]
struct CanTpGroupDraft {
    req: String,
    resp: String,
    func: String,
}

#[derive(Clone)]
struct CanTpDraft {
    enabled: bool,
    name: String,
    channel: u8,
    extended: bool,
    groups: [CanTpGroupDraft; 3],
}

impl CanTpDraft {
    fn blank(name: String, channel: u8) -> Self {
        Self {
            enabled: true,
            name,
            channel: channel.clamp(1, 64),
            extended: false,
            groups: [
                CanTpGroupDraft::default(),
                CanTpGroupDraft::default(),
                CanTpGroupDraft::default(),
            ],
        }
    }

    fn from_config(c: &CanTpConfig) -> Self {
        let mut groups = [
            CanTpGroupDraft::default(),
            CanTpGroupDraft::default(),
            CanTpGroupDraft::default(),
        ];
        for (i, g) in c.groups.iter().take(3).enumerate() {
            groups[i] = CanTpGroupDraft {
                req: format!("{:X}", g.req_id),
                resp: format!("{:X}", g.resp_id),
                func: g.func_id.map(|f| format!("{f:X}")).unwrap_or_default(),
            };
        }
        Self {
            enabled: c.enabled,
            name: c.name.clone(),
            channel: c.channel,
            extended: c.extended,
            groups,
        }
    }
}

fn fmt_can_id(id: u32, extended: bool) -> String {
    if extended {
        format!("{id:08X}")
    } else {
        format!("{id:03X}")
    }
}

fn parse_hex_id(s: &str) -> Result<u32, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err("为空".into());
    }
    let t2 = t
        .strip_prefix("0x")
        .or_else(|| t.strip_prefix("0X"))
        .unwrap_or(t);
    if t2.is_empty() {
        return Err("不是有效的十六进制数".into());
    }
    u32::from_str_radix(t2, 16).map_err(|_| "不是有效的十六进制数".into())
}

fn validate_cantp_drafts(drafts: &[CanTpDraft]) -> Result<Vec<CanTpConfig>, String> {
    let mut out = Vec::new();
    let mut ids: HashMap<u8, HashMap<u32, String>> = HashMap::new();
    let mut funcs: HashMap<u8, HashMap<u32, String>> = HashMap::new();
    for (ci, d) in drafts.iter().enumerate() {
        let name = if d.name.trim().is_empty() {
            format!("CAN-TP {}", ci + 1)
        } else {
            d.name.trim().to_string()
        };
        let prefix = format!("第 {} 条配置（{}）", ci + 1, name);
        if d.channel == 0 || d.channel > 64 {
            return Err(format!("{prefix}：通道号需在 CH1 ~ CH64 之间"));
        }
        let max_id = if d.extended {
            0x1FFF_FFFFu32
        } else {
            0x7FFu32
        };
        let bits = if d.extended {
            "29 位扩展帧 ≤ 1FFFFFFF"
        } else {
            "11 位标准帧 ≤ 7FF"
        };
        let mut groups: Vec<CanTpIdGroup> = Vec::new();
        for (gi, gd) in d.groups.iter().enumerate() {
            let rs = gd.req.trim();
            let ss = gd.resp.trim();
            let fs = gd.func.trim();
            if rs.is_empty() && ss.is_empty() && fs.is_empty() {
                if gi == 0 {
                    return Err(format!("{prefix}：第 1 组请求 ID/响应 ID 不能为空"));
                }
                continue;
            }
            let gdesc = format!("{prefix}第 {} 组", gi + 1);
            if rs.is_empty() || ss.is_empty() {
                return Err(format!("{gdesc}：请求 ID 与响应 ID 需同时填写"));
            }
            let req = parse_hex_id(rs).map_err(|e| format!("{gdesc} 请求 ID「{rs}」{e}"))?;
            let resp = parse_hex_id(ss).map_err(|e| format!("{gdesc} 响应 ID「{ss}」{e}"))?;
            if req == 0 {
                return Err(format!("{gdesc}：请求 ID 不能为 0"));
            }
            if resp == 0 {
                return Err(format!("{gdesc}：响应 ID 不能为 0"));
            }
            if req > max_id {
                return Err(format!(
                    "{gdesc}：请求 ID 0x{req:X} 超出范围（{bits}）"
                ));
            }
            if resp > max_id {
                return Err(format!(
                    "{gdesc}：响应 ID 0x{resp:X} 超出范围（{bits}）"
                ));
            }
            if req == resp {
                return Err(format!("{gdesc}：请求 ID 与响应 ID 不能相同（0x{req:X}）"));
            }
            let func = if fs.is_empty() {
                None
            } else {
                let f = parse_hex_id(fs).map_err(|e| format!("{gdesc} 功能寻址 ID「{fs}」{e}"))?;
                if f == 0 {
                    return Err(format!("{gdesc}：功能寻址 ID 不能为 0"));
                }
                if f > max_id {
                    return Err(format!(
                        "{gdesc}：功能寻址 ID 0x{f:X} 超出范围（{bits}）"
                    ));
                }
                if f == req || f == resp {
                    return Err(format!(
                        "{gdesc}：功能寻址 ID 不能与本组请求/响应 ID 相同（0x{f:X}）"
                    ));
                }
                if let Some(prev) = ids.get(&d.channel).and_then(|m| m.get(&f)) {
                    return Err(format!(
                        "{gdesc}：功能寻址 ID 0x{f:X} 与{prev}的请求/响应 ID 冲突"
                    ));
                }
                Some(f)
            };
            for (val, kind) in [(req, "请求 ID"), (resp, "响应 ID")] {
                if let Some(prev) = ids.get(&d.channel).and_then(|m| m.get(&val)) {
                    return Err(format!("{gdesc}：{kind} 0x{val:X} 与{prev}重复"));
                }
                if let Some(prev) = funcs.get(&d.channel).and_then(|m| m.get(&val)) {
                    return Err(format!(
                        "{gdesc}：{kind} 0x{val:X} 与{prev}的功能寻址 ID 冲突"
                    ));
                }
            }
            ids.entry(d.channel)
                .or_default()
                .insert(req, format!("{gdesc}请求 ID"));
            ids.entry(d.channel)
                .or_default()
                .insert(resp, format!("{gdesc}响应 ID"));
            if let Some(f) = func {
                funcs
                    .entry(d.channel)
                    .or_default()
                    .entry(f)
                    .or_insert_with(|| gdesc.clone());
            }
            groups.push(CanTpIdGroup {
                req_id: req,
                resp_id: resp,
                func_id: func,
            });
        }
        if groups.is_empty() {
            return Err(format!("{prefix}：至少需要配置第 1 组请求 ID/响应 ID"));
        }
        out.push(CanTpConfig {
            enabled: d.enabled,
            name,
            channel: d.channel,
            extended: d.extended,
            groups,
        });
    }
    Ok(out)
}

fn payload_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum TimeFormat {
    Relative,
    Absolute,
}

impl TimeFormat {
    fn label(self) -> &'static str {
        match self {
            TimeFormat::Relative => "相对时间 (s)",
            TimeFormat::Absolute => "绝对时间 (日期 时分秒.毫秒)",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct ColPreset {
    name: String,
    cols: Vec<bool>,
}

fn preset_cols(keys: &[&str]) -> Vec<bool> {
    TRACE_COLS
        .iter()
        .map(|c| keys.contains(&c.key()))
        .collect()
}

fn builtin_col_presets() -> Vec<ColPreset> {
    vec![
        ColPreset {
            name: "CAN 默认".into(),
            cols: preset_cols(&[
                "time",
                "channel",
                "channel_name",
                "dir",
                "kind",
                "id",
                "name",
                "len",
                "data",
                "tp",
            ]),
        },
        ColPreset {
            name: "CAN FD".into(),
            cols: preset_cols(&[
                "time",
                "channel",
                "channel_name",
                "dir",
                "kind",
                "id",
                "name",
                "len",
                "data",
                "tp",
                "info",
            ]),
        },
        ColPreset {
            name: "ETH".into(),
            cols: preset_cols(&[
                "time",
                "channel_name",
                "name",
                "src_mac",
                "dst_mac",
                "vlan",
                "ethertype",
                "src_ip",
                "dst_ip",
                "src_port",
                "dst_port",
            ]),
        },
    ]
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
enum SampleStyle {
    #[default]
    None,
    Square,
    Circle,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct GraphCols {
    #[serde(default)]
    hex: bool,
    #[serde(default)]
    bin: bool,
    #[serde(default)]
    dy: bool,
    #[serde(default = "default_true")]
    min: bool,
    #[serde(default = "default_true")]
    max: bool,
}

fn default_true() -> bool {
    true
}

impl Default for GraphCols {
    fn default() -> Self {
        Self {
            hex: false,
            bin: false,
            dy: false,
            min: true,
            max: true,
        }
    }
}

fn default_graph_axis_font() -> f32 {
    10.5
}

fn default_graph_legend_font() -> f32 {
    11.0
}

fn default_graph_line_width() -> f32 {
    1.6
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
struct AxisFormat {
    #[serde(default)]
    min: Option<f64>,
    #[serde(default)]
    max: Option<f64>,
    #[serde(default)]
    major: Option<f64>,
    #[serde(default)]
    minor: Option<f64>,
    #[serde(default)]
    decimals: Option<u8>,
}

impl AxisFormat {
    fn sanitized(self) -> Self {
        let num = |v: Option<f64>| v.filter(|x| x.is_finite());
        let pos = |v: Option<f64>| v.filter(|x| x.is_finite() && *x > 0.0);
        Self {
            min: num(self.min),
            max: num(self.max),
            major: pos(self.major),
            minor: pos(self.minor),
            decimals: self.decimals.map(|d| d.min(6)),
        }
    }

    fn base_range(&self, auto_lo: f64, auto_hi: f64) -> (f64, f64) {
        let lo0 = if auto_lo.is_finite() { auto_lo } else { 0.0 };
        let hi0 = if auto_hi.is_finite() && auto_hi > lo0 {
            auto_hi
        } else {
            lo0 + 1.0
        };
        let span = (hi0 - lo0).max(1e-9);
        let min = self.min.filter(|v| v.is_finite());
        let max = self.max.filter(|v| v.is_finite());
        match (min, max) {
            (Some(a), Some(b)) if b > a => (a, b),
            (Some(a), Some(_)) => (a, a + span),
            (Some(a), None) => {
                if a < hi0 {
                    (a, hi0)
                } else {
                    (a, a + span)
                }
            }
            (None, Some(b)) => {
                if b > lo0 {
                    (lo0, b)
                } else {
                    (b - span, b)
                }
            }
            (None, None) => (lo0, hi0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
struct AxisPair {
    #[serde(default)]
    x: AxisFormat,
    #[serde(default)]
    y: AxisFormat,
}

#[derive(Clone, Default)]
struct AxisDraft {
    min: String,
    max: String,
    major: String,
    minor: String,
    decimals: Option<u8>,
}

fn fmt_axis_input(v: f64) -> String {
    let s = v.to_string();
    if s == "-0" { "0".to_string() } else { s }
}

impl AxisDraft {
    fn from_format(f: &AxisFormat) -> Self {
        Self {
            min: f.min.map(fmt_axis_input).unwrap_or_default(),
            max: f.max.map(fmt_axis_input).unwrap_or_default(),
            major: f.major.map(fmt_axis_input).unwrap_or_default(),
            minor: f.minor.map(fmt_axis_input).unwrap_or_default(),
            decimals: f.decimals.map(|d| d.min(9)),
        }
    }

    fn parse(&self, axis: &str) -> Result<AxisFormat, String> {
        let parse_opt = |s: &str, name: &str, positive: bool| -> Result<Option<f64>, String> {
            let t = s.trim();
            if t.is_empty() || t.eq_ignore_ascii_case("auto") || t == "自动" {
                return Ok(None);
            }
            let v: f64 = t
                .parse()
                .map_err(|_| format!("{axis}轴{name}不是有效数字"))?;
            if !v.is_finite() {
                return Err(format!("{axis}轴{name}必须是有限数字"));
            }
            if positive && v <= 0.0 {
                return Err(format!("{axis}轴{name}必须大于 0"));
            }
            Ok(Some(v))
        };
        let min = parse_opt(&self.min, "最小值", false)?;
        let max = parse_opt(&self.max, "最大值", false)?;
        let major = parse_opt(&self.major, "大刻度间隔", true)?;
        let minor = parse_opt(&self.minor, "小刻度间隔", true)?;
        if let (Some(a), Some(b)) = (min, max) {
            if a >= b {
                return Err(format!("{axis}轴最小值必须小于最大值"));
            }
        }
        if let (Some(a), Some(b)) = (major, minor) {
            if b >= a {
                return Err(format!("{axis}轴小刻度间隔必须小于大刻度间隔"));
            }
        }
        Ok(AxisFormat {
            min,
            max,
            major,
            minor,
            decimals: self.decimals.map(|d| d.min(6)),
        })
    }
}

fn axis_editor_ui(ui: &mut egui::Ui, id: &str, draft: &mut AxisDraft) -> bool {
    let mut changed = false;
    egui::Grid::new(format!("{id}_grid"))
        .num_columns(4)
        .spacing([8.0, 5.0])
        .show(ui, |ui| {
            ui.label(RichText::new("最小值").color(weak()).size(11.5));
            changed |= ui
                .add(
                    egui::TextEdit::singleline(&mut draft.min)
                        .desired_width(92.0)
                        .hint_text("自动"),
                )
                .changed();
            ui.label(RichText::new("最大值").color(weak()).size(11.5));
            changed |= ui
                .add(
                    egui::TextEdit::singleline(&mut draft.max)
                        .desired_width(92.0)
                        .hint_text("自动"),
                )
                .changed();
            ui.end_row();

            ui.label(RichText::new("大刻度间隔").color(weak()).size(11.5));
            changed |= ui
                .add(
                    egui::TextEdit::singleline(&mut draft.major)
                        .desired_width(92.0)
                        .hint_text("自动"),
                )
                .changed();
            ui.label(RichText::new("小刻度间隔").color(weak()).size(11.5));
            changed |= ui
                .add(
                    egui::TextEdit::singleline(&mut draft.minor)
                        .desired_width(92.0)
                        .hint_text("自动"),
                )
                .changed();
            ui.end_row();

            ui.label(RichText::new("小数点后几位").color(weak()).size(11.5));
            let dec_label = match draft.decimals {
                None => "自动".to_string(),
                Some(d) => format!("{d} 位"),
            };
            egui::ComboBox::from_id_salt(format!("{id}_dec"))
                .width(92.0)
                .selected_text(dec_label)
                .show_ui(ui, |ui| {
                    if ui.selectable_label(draft.decimals.is_none(), "自动").clicked() {
                        draft.decimals = None;
                        changed = true;
                    }
                    for d in 0u8..=6 {
                        if ui
                            .selectable_label(draft.decimals == Some(d), format!("{d} 位"))
                            .clicked()
                        {
                            draft.decimals = Some(d);
                            changed = true;
                        }
                    }
                });
            ui.end_row();
        });
    changed
}

fn pad_y_range(vmin: f64, vmax: f64) -> (f64, f64) {
    if (vmax - vmin).abs() < 1e-12 {
        let mid = if vmin.is_finite() { vmin } else { 0.0 };
        (mid - 1.0, mid + 1.0)
    } else {
        let p = (vmax - vmin) * 0.08;
        (vmin - p, vmax + p)
    }
}

fn clamp_x_view(base: (f64, f64), zoom: Option<(f64, f64)>) -> (f64, f64) {
    let (lo, hi) = base;
    let span = (hi - lo).max(1e-12);
    let (a, b) = match zoom {
        Some((a, b)) if a.is_finite() && b.is_finite() && b > a => (a, b),
        _ => return base,
    };
    let a = a.clamp(lo, hi);
    let b = b.clamp(lo, hi);
    // Max-zoom spans can land a few ulps below span * 1e-4; keep them instead of resetting to base.
    if b - a < span * 1e-4 * (1.0 - 1e-6) {
        base
    } else {
        (a, b)
    }
}

fn set_x_zoom_result(base: (f64, f64), mut a: f64, mut b: f64) -> Option<(f64, f64)> {
    let (lo, hi) = base;
    let span = (hi - lo).max(1e-12);
    if a < lo {
        b += lo - a;
        a = lo;
    }
    if b > hi {
        a -= b - hi;
        b = hi;
    }
    a = a.max(lo);
    b = b.min(hi);
    if (b - a) >= span * 0.999 {
        None
    } else {
        Some((a, b))
    }
}

fn zoom_x_view_at(
    base: (f64, f64),
    view: (f64, f64),
    frac: f64,
    factor: f64,
) -> Option<(f64, f64)> {
    let span = (view.1 - view.0).max(1e-12);
    let base_span = (base.1 - base.0).max(1e-12);
    let cur = view.0 + frac.clamp(0.0, 1.0) * span;
    let nspan = (span * factor).clamp(base_span * 1e-4, base_span);
    let a = cur - (cur - view.0) * (nspan / span);
    set_x_zoom_result(base, a, a + nspan)
}

fn pan_x_view_by(base: (f64, f64), view: (f64, f64), delta_frac: f64) -> Option<(f64, f64)> {
    let span = (view.1 - view.0).max(1e-12);
    let a = view.0 - delta_frac * span;
    set_x_zoom_result(base, a, a + span)
}

fn zoom_x_view_factor(base: (f64, f64), view: (f64, f64), factor: f64) -> Option<(f64, f64)> {
    let base_span = (base.1 - base.0).max(1e-12);
    let span = (view.1 - view.0).max(1e-12);
    let center = 0.5 * (view.0 + view.1);
    let nspan = (span * factor).clamp(base_span * 1e-4, base_span);
    let a = center - nspan * 0.5;
    set_x_zoom_result(base, a, a + nspan)
}

fn clamp_y_pan(pan: f64, ys: f64) -> f64 {
    let ys = ys.max(0.25);
    let half = 0.5 / ys;
    pan.clamp(half.min(0.5), (1.0 - half).max(0.5))
}

#[derive(Default)]
struct GraphSnapCache {
    ver: u64,
    xy: bool,
    x_sig: Option<SignalKey>,
    keys: Vec<SignalKey>,
    vals: Vec<f64>,
}

fn ensure_graph_snap(
    cache: &mut GraphSnapCache,
    ver: u64,
    series: &HashMap<SignalKey, Vec<(f64, f64)>>,
    visible: &[SignalKey],
    xy: bool,
    x_sig: Option<&SignalKey>,
) {
    if cache.ver == ver
        && cache.xy == xy
        && cache.x_sig.as_ref() == x_sig
        && cache.keys.as_slice() == visible
    {
        return;
    }
    let mut vals: Vec<f64> = Vec::new();
    if xy {
        if let Some(k) = x_sig {
            if let Some(pts) = series.get(k) {
                vals.extend(pts.iter().map(|(_, v)| *v).filter(|v| v.is_finite()));
            }
        }
    } else {
        for k in visible {
            if let Some(pts) = series.get(k) {
                vals.extend(pts.iter().map(|(t, _)| *t).filter(|t| t.is_finite()));
            }
        }
    }
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    vals.dedup();
    *cache = GraphSnapCache {
        ver,
        xy,
        x_sig: x_sig.cloned(),
        keys: visible.to_vec(),
        vals,
    };
}

fn snap_index(vals: &[f64], x: f64) -> usize {
    let idx = vals.partition_point(|v| *v < x);
    if idx == 0 {
        return 0;
    }
    if idx >= vals.len() {
        return vals.len() - 1;
    }
    if x - vals[idx - 1] <= vals[idx] - x {
        idx - 1
    } else {
        idx
    }
}

fn snap_nearest(vals: &[f64], x: f64) -> f64 {
    if vals.is_empty() || !x.is_finite() {
        return x;
    }
    vals[snap_index(vals, x)]
}

fn nice_step(span: f64, target: f64) -> f64 {
    let span = span.abs();
    if !span.is_finite() || span <= 0.0 {
        return 1.0;
    }
    let raw = (span / target.max(1.0)).max(1e-12);
    let exp = raw.log10().floor();
    let base = 10f64.powf(exp);
    let frac = raw / base;
    let nice = if frac <= 1.0 {
        1.0
    } else if frac <= 2.0 {
        2.0
    } else if frac <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * base
}

fn build_ticks(lo: f64, hi: f64, step: f64) -> Vec<f64> {
    if !(hi > lo) || !(step > 0.0) || !lo.is_finite() || !hi.is_finite() {
        return Vec::new();
    }
    let est = ((hi - lo) / step).ceil();
    if !est.is_finite() || est > 400.0 {
        return Vec::new();
    }
    let first = (lo / step).ceil() * step;
    let mut ticks = Vec::new();
    let mut k = 0u32;
    loop {
        let t = first + step * k as f64;
        if t > hi + step * 1e-7 {
            break;
        }
        if t >= lo - step * 1e-7 {
            ticks.push(if t.abs() < step * 1e-9 { 0.0 } else { t });
        }
        k += 1;
        if k > 420 {
            break;
        }
    }
    ticks
}

fn compute_axis_ticks(
    lo: f64,
    hi: f64,
    major: Option<f64>,
    minor: Option<f64>,
    target: f64,
) -> (Vec<f64>, Vec<f64>, f64) {
    let span = (hi - lo).abs();
    if !span.is_finite() || span <= 0.0 {
        return (Vec::new(), Vec::new(), 1.0);
    }
    let auto_major = nice_step(span, target);
    let mut mstep = major
        .filter(|s| s.is_finite() && *s > 0.0)
        .unwrap_or(auto_major);
    let mut mt = build_ticks(lo, hi, mstep);
    if mt.is_empty() {
        mstep = auto_major;
        mt = build_ticks(lo, hi, mstep);
    }
    let auto_minor = {
        let exp = mstep.abs().log10().floor();
        let base = 10f64.powf(exp);
        let mant = mstep / base;
        let div = if (mant - 2.0).abs() < 0.15 || (mant - 0.2).abs() < 0.15 {
            4.0
        } else {
            5.0
        };
        mstep / div
    };
    let mstep_minor = minor
        .filter(|s| s.is_finite() && *s > 0.0 && *s < mstep * (1.0 - 1e-9))
        .unwrap_or(auto_minor);
    let minor_ticks = build_ticks(lo, hi, mstep_minor)
        .into_iter()
        .filter(|t| {
            let ratio = t / mstep;
            (ratio - ratio.round()).abs() > 1e-5
        })
        .collect();
    (mt, minor_ticks, mstep)
}

fn fmt_axis_num(v: f64, decimals: Option<u8>, auto_dec: usize) -> String {
    let d = decimals.map(|x| x as usize).unwrap_or(auto_dec).min(9);
    let mut s = format!("{:.*}", d, v);
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s.remove(0);
    }
    s
}

#[derive(Clone, Serialize, Deserialize)]
struct GraphConfig {
    name: String,
    signals: Vec<SignalKey>,
    x_signal: Option<SignalKey>,
    #[serde(default)]
    samples: Vec<(SignalKey, SampleStyle)>,
}

pub const MAX_TRACE_INSTANCES: usize = 4;
pub const MAX_GRAPHICS_INSTANCES: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
enum WinKind {
    Project,
    Trace(u8),
    Graphics(u8),
    Stats,
}

const WIN_KINDS: [WinKind; 10] = [
    WinKind::Project,
    WinKind::Trace(0),
    WinKind::Trace(1),
    WinKind::Trace(2),
    WinKind::Trace(3),
    WinKind::Graphics(0),
    WinKind::Graphics(1),
    WinKind::Graphics(2),
    WinKind::Graphics(3),
    WinKind::Stats,
];

const MAX_DESKTOPS: usize = 10;

impl WinKind {
    fn idx(self) -> usize {
        match self {
            WinKind::Project => 0,
            WinKind::Trace(n) => 1 + n as usize,
            WinKind::Graphics(n) => 5 + n as usize,
            WinKind::Stats => 9,
        }
    }
    fn key(self) -> &'static str {
        match self {
            WinKind::Project => "project",
            WinKind::Trace(0) => "trace1",
            WinKind::Trace(1) => "trace2",
            WinKind::Trace(2) => "trace3",
            WinKind::Trace(3) => "trace4",
            WinKind::Trace(_) => "trace4",
            WinKind::Graphics(0) => "graphics1",
            WinKind::Graphics(1) => "graphics2",
            WinKind::Graphics(2) => "graphics3",
            WinKind::Graphics(3) => "graphics4",
            WinKind::Graphics(_) => "graphics4",
            WinKind::Stats => "stats",
        }
    }
    fn title(self) -> &'static str {
        match self {
            WinKind::Project => "工程配置",
            WinKind::Trace(0) => "Trace 1 报文",
            WinKind::Trace(1) => "Trace 2 报文",
            WinKind::Trace(2) => "Trace 3 报文",
            WinKind::Trace(3) => "Trace 4 报文",
            WinKind::Trace(_) => "Trace 4 报文",
            WinKind::Graphics(0) => "Graphics 1 曲线",
            WinKind::Graphics(1) => "Graphics 2 曲线",
            WinKind::Graphics(2) => "Graphics 3 曲线",
            WinKind::Graphics(3) => "Graphics 4 曲线",
            WinKind::Graphics(_) => "Graphics 4 曲线",
            WinKind::Stats => "Statistics 统计",
        }
    }
    fn short_label(self) -> &'static str {
        match self {
            WinKind::Project => "工程配置",
            WinKind::Trace(0) => "Trace 1",
            WinKind::Trace(1) => "Trace 2",
            WinKind::Trace(2) => "Trace 3",
            WinKind::Trace(3) => "Trace 4",
            WinKind::Trace(_) => "Trace 4",
            WinKind::Graphics(0) => "Graphics 1",
            WinKind::Graphics(1) => "Graphics 2",
            WinKind::Graphics(2) => "Graphics 3",
            WinKind::Graphics(3) => "Graphics 4",
            WinKind::Graphics(_) => "Graphics 4",
            WinKind::Stats => "Statistics",
        }
    }
    fn default_rel(self) -> [f32; 2] {
        match self {
            WinKind::Project => [10.0, 10.0],
            WinKind::Trace(n) => [510.0 + 34.0 * n as f32, 10.0 + 28.0 * n as f32],
            WinKind::Graphics(n) => [140.0 + 34.0 * n as f32, 80.0 + 28.0 * n as f32],
            WinKind::Stats => [240.0, 120.0],
        }
    }
    fn default_size(self) -> [f32; 2] {
        match self {
            WinKind::Project => [500.0, 660.0],
            WinKind::Trace(_) => [880.0, 650.0],
            WinKind::Graphics(_) => [1020.0, 600.0],
            WinKind::Stats => [880.0, 540.0],
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct WinState {
    open: bool,
    pos: [f32; 2],
    size: [f32; 2],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WinLayout {
    SideBySide,
    Stacked,
    MainLeft,
    MainTop,
    Grid,
    Single,
    Cascade,
}

impl WinLayout {
    const CARDS: [WinLayout; 6] = [
        Self::SideBySide,
        Self::Stacked,
        Self::MainLeft,
        Self::MainTop,
        Self::Grid,
        Self::Single,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::SideBySide => "左右分屏",
            Self::Stacked => "上下分屏",
            Self::MainLeft => "左主右辅",
            Self::MainTop => "上主下辅",
            Self::Grid => "四宫格",
            Self::Single => "单窗铺满",
            Self::Cascade => "层叠",
        }
    }
    fn hint(self) -> &'static str {
        match self {
            Self::SideBySide => "打开的窗口等宽并排（2 个左右各半，3 个三栏，4 个 2×2，更多按 3×2/4×2/3 列自适应网格）",
            Self::Stacked => "打开的窗口等高上下排列（2 个上下各半，3 个三层，4 个 2×2，更多按 3×2/4×2/3 列自适应网格）",
            Self::MainLeft => "主窗口（优先 Trace）占左侧约六成，其余窗口在右侧上下堆叠",
            Self::MainTop => "主窗口（优先 Trace）占上方约六成，其余窗口在下方并排",
            Self::Grid => "四宫格等分（3 个窗口时第三个横跨底部，5 个以上按 3×2/4×2/3 列自适应网格）",
            Self::Single => "把主窗口（优先 Trace）铺满当前桌面，其余窗口留在后面",
            Self::Cascade => "窗口按 28px 阶梯错开层叠",
        }
    }
}

impl WinState {
    fn closed(kind: WinKind) -> Self {
        Self {
            open: false,
            pos: kind.default_rel(),
            size: kind.default_size(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct DesktopState {
    name: String,
    wins: Vec<WinState>,
    #[serde(default)]
    detached: bool,
    #[serde(default)]
    detached_pos: Option<[f32; 2]>,
    #[serde(default)]
    detached_size: Option<[f32; 2]>,
}

fn default_desktop(idx: usize) -> DesktopState {
    let mut wins: Vec<WinState> = WIN_KINDS.iter().map(|k| WinState::closed(*k)).collect();
    if idx == 0 {
        wins[WinKind::Project.idx()].open = true;
        wins[WinKind::Trace(0).idx()].open = true;
    }
    DesktopState {
        name: format!("桌面 {}", idx + 1),
        wins,
        detached: false,
        detached_pos: None,
        detached_size: None,
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Settings {
    #[serde(default)]
    trace_presets: Vec<ColPreset>,
    /// Legacy global graph configs from older versions; migrated into the opened project once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    graph_configs: Vec<GraphConfig>,
    #[serde(default)]
    time_format: Option<TimeFormat>,
    #[serde(default)]
    trace_preset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    graph_config: Option<String>,
    #[serde(default)]
    desktops: Vec<DesktopState>,
    #[serde(default)]
    active_desktop: usize,
    #[serde(default = "default_graph_axis_font")]
    graph_axis_font: f32,
    #[serde(default = "default_graph_legend_font")]
    graph_legend_font: f32,
    #[serde(default)]
    graph_cols: GraphCols,
    #[serde(default)]
    graph_samples: Vec<(SignalKey, SampleStyle)>,
    #[serde(default = "default_graph_line_width")]
    graph_line_width: f32,
    #[serde(default)]
    graph_x_decimals: Option<u8>,
    #[serde(default)]
    graph_axis_x: AxisFormat,
    #[serde(default)]
    graph_axis_y: AxisFormat,
    #[serde(default)]
    graph_signal_axes: Vec<(SignalKey, AxisPair)>,
    #[serde(default = "default_true")]
    graph_show_grid: bool,
    #[serde(default)]
    graph_x_per_subplot: bool,
    #[serde(default)]
    graph_line_widths: Vec<(SignalKey, f32)>,
    #[serde(default = "default_trace_auto_window_rows")]
    trace_auto_window_rows: usize,
    #[serde(default)]
    ui_theme: UiTheme,
}

fn default_trace_auto_window_rows() -> usize {
    TRACE_AUTO_WINDOW_ROWS_DEFAULT
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            trace_presets: Vec::new(),
            graph_configs: Vec::new(),
            time_format: None,
            trace_preset: None,
            graph_config: None,
            desktops: Vec::new(),
            active_desktop: 0,
            graph_axis_font: default_graph_axis_font(),
            graph_legend_font: default_graph_legend_font(),
            graph_cols: GraphCols::default(),
            graph_samples: Vec::new(),
            graph_line_width: default_graph_line_width(),
            graph_x_decimals: None,
            graph_axis_x: AxisFormat::default(),
            graph_axis_y: AxisFormat::default(),
            graph_signal_axes: Vec::new(),
            graph_show_grid: true,
            graph_x_per_subplot: false,
            graph_line_widths: Vec::new(),
            trace_auto_window_rows: TRACE_AUTO_WINDOW_ROWS_DEFAULT,
            ui_theme: UiTheme::default(),
        }
    }
}

fn settings_path() -> PathBuf {
    let dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|x| x.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    dir.join("canlog-studio.settings.json")
}

fn load_settings() -> Settings {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn fmt_phys_hex(v: f64) -> String {
    let n = v.round() as i64;
    if n < 0 {
        format!("-0x{:X}", n.unsigned_abs())
    } else {
        format!("0x{:X}", n)
    }
}

fn fmt_phys_bin(v: f64) -> String {
    let n = v.round() as i64;
    if n < 0 {
        format!("-0b{:b}", n.unsigned_abs())
    } else {
        format!("0b{:b}", n)
    }
}

fn format_unix_abs(unix: f64) -> String {
    let total_ms = (unix * 1000.0).round() as i64;
    let secs = total_ms.div_euclid(1000);
    let ms = total_ms.rem_euclid(1000);
    let days = secs.div_euclid(86400);
    let sod = secs.rem_euclid(86400);
    let h = sod / 3600;
    let mi = (sod % 3600) / 60;
    let sec = sod % 60;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
        y, m, d, h, mi, sec, ms
    )
}

pub struct TraceFilterPopup {
    col: TraceCol,
    pos: egui::Pos2,
    draft_q: String,
    draft_sel: HashSet<String>,
}

pub struct TraceState {
    pub filter_text: String,
    pub filter_text_edit: String,
    pub filter_dirty: bool,
    pub filter_id: String,
    pub filter_name: String,
    pub filter_len: String,
    pub filter_data: String,
    pub filter_time: String,
    pub filter_info: String,
    pub filter_sel: HashMap<TraceCol, HashSet<String>>,
    pub filter_col_q: HashMap<TraceCol, String>,
    pub col_value_cache: HashMap<TraceCol, Vec<ColCand>>,
    pub trace_col_popup: Option<TraceFilterPopup>,
    pub selected_row: Option<usize>,
    pub columns: TraceColumns,
    pub trace_mode: DisplayMode,
    pub trace_sort: Option<(TraceCol, bool)>,
    pub trace_widths: [f32; TRACE_COL_COUNT],
    pub jump_time: String,
    pub jump_row: Option<usize>,
    pub filtered: Vec<usize>,
    pub filter_all: bool,
    pub view_rows: Vec<usize>,
    pub view_dirty: bool,
    pub trace_expanded: HashSet<usize>,
    pub trace_expanded_view: Vec<(usize, f32)>,
    pub trace_scroll_offset: f64,
    pub trace_detail_height: f32,
    pub trace_time_window: Option<(f64, f64)>,
    pub trace_window_auto: bool,
    pub trace_window_locked: bool,
    pub show_time_window_dialog: bool,
    pub tw_start_edit: String,
    pub tw_end_edit: String,
    pub tw_threshold_edit: String,
    pub tw_msg: String,
    pub show_preset_save: bool,
    pub preset_name_edit: String,
}

impl TraceState {
    pub fn fresh(frame_count: usize) -> Self {
        Self {
            filter_text: String::new(),
            filter_text_edit: String::new(),
            filter_dirty: true,
            filter_id: String::new(),
            filter_name: String::new(),
            filter_len: String::new(),
            filter_data: String::new(),
            filter_time: String::new(),
            filter_info: String::new(),
            filter_sel: HashMap::new(),
            filter_col_q: HashMap::new(),
            col_value_cache: HashMap::new(),
            trace_col_popup: None,
            selected_row: None,
            columns: TraceColumns::default(),
            trace_mode: DisplayMode::Sequential,
            trace_sort: Some((TraceCol::Time, true)),
            trace_widths: DEFAULT_TRACE_WIDTHS,
            jump_time: String::new(),
            jump_row: None,
            filtered: Vec::new(),
            filter_all: true,
            view_rows: Vec::new(),
            view_dirty: true,
            trace_expanded: HashSet::new(),
            trace_expanded_view: Vec::new(),
            trace_scroll_offset: 0.0,
            trace_detail_height: DEFAULT_TRACE_DETAIL_H,
            trace_time_window: None,
            trace_window_auto: false,
            trace_window_locked: false,
            show_time_window_dialog: false,
            tw_start_edit: String::new(),
            tw_end_edit: String::new(),
            tw_threshold_edit: String::new(),
            tw_msg: String::new(),
            show_preset_save: false,
            preset_name_edit: String::new(),
        }
    }

    pub fn reset_for_log(&mut self, frame_count: usize) {
        self.filter_dirty = true;
        self.filter_text_edit = self.filter_text.clone();
        self.col_value_cache.clear();
        self.trace_col_popup = None;
        self.selected_row = None;
        self.jump_row = None;
        self.filtered.clear();
        self.filter_all = true;
        self.view_rows.clear();
        self.view_dirty = true;
        self.trace_expanded.clear();
        self.trace_expanded_view.clear();
        self.trace_scroll_offset = 0.0;
        self.trace_time_window = None;
        self.trace_window_auto = false;
        self.trace_window_locked = false;
        self.show_time_window_dialog = false;
        self.tw_start_edit.clear();
        self.tw_end_edit.clear();
        self.tw_threshold_edit.clear();
        self.tw_msg.clear();
        self.show_preset_save = false;
    }
}

impl Default for TraceState {
    fn default() -> Self {
        Self::fresh(0)
    }
}

pub struct GraphicsState {
    pub catalog_filter: String,
    pub catalog_visible: Vec<usize>,
    pub catalog_dirty: bool,
    pub selected_signals: Vec<SignalKey>,
    pub graph_hidden: HashSet<SignalKey>,
    pub graph_x_signal: Option<SignalKey>,
    pub graph_y_separate: bool,
    pub graph_show_values: bool,
    pub graph_zoom: Option<(f64, f64)>,
    pub graph_cursor_a: Option<f64>,
    pub graph_cursor_b: Option<f64>,
    pub graph_active_cursor: u8,
    pub graph_diff: bool,
    pub graph_drag_cursor: u8,
    pub graph_snap: GraphSnapCache,
    pub graph_readout_pos: egui::Vec2,
    pub graph_readout_size: egui::Vec2,
    pub graph_readout_visible: bool,
    pub graph_drag_readout: bool,
    pub graph_add_dialog: bool,
    pub graph_units: HashMap<SignalKey, String>,
    pub graph_y_scale: f64,
    pub graph_y_pan: f64,
    pub graph_sig_zoom: HashMap<SignalKey, (f64, f64)>,
    pub graph_sig_y_scale: HashMap<SignalKey, f64>,
    pub graph_sig_y_pan: HashMap<SignalKey, f64>,
    pub graph_drag_signal: Option<SignalKey>,
    pub graph_hover_x: Option<f64>,
    pub graph_config_name: String,
    pub show_graph_cfg_save: bool,
    pub graph_cfg_name_edit: String,
    pub show_graph_display: bool,
    pub graph_axis_dlg_is_sep: bool,
    pub graph_axis_dlg_target: Option<SignalKey>,
    pub graph_axis_dlg_x: AxisDraft,
    pub graph_axis_dlg_y: AxisDraft,
    pub graph_axis_dlg_error: String,
    pub graph_export_dialog: bool,
    pub graph_export_sel: HashSet<SignalKey>,
    pub graph_export_range: u8,
    pub graph_export_path: String,
    pub graph_export_msg: String,
}

impl Default for GraphicsState {
    fn default() -> Self {
        Self {
            catalog_filter: String::new(),
            catalog_visible: Vec::new(),
            catalog_dirty: true,
            selected_signals: Vec::new(),
            graph_hidden: HashSet::new(),
            graph_x_signal: None,
            graph_y_separate: false,
            graph_show_values: true,
            graph_zoom: None,
            graph_cursor_a: None,
            graph_cursor_b: None,
            graph_active_cursor: 1,
            graph_diff: false,
            graph_drag_cursor: 0,
            graph_snap: GraphSnapCache::default(),
            graph_readout_pos: egui::vec2(8.0, 20.0),
            graph_readout_size: egui::Vec2::ZERO,
            graph_readout_visible: false,
            graph_drag_readout: false,
            graph_add_dialog: false,
            graph_units: HashMap::new(),
            graph_y_scale: 1.0,
            graph_y_pan: 0.0,
            graph_sig_zoom: HashMap::new(),
            graph_sig_y_scale: HashMap::new(),
            graph_sig_y_pan: HashMap::new(),
            graph_drag_signal: None,
            graph_hover_x: None,
            graph_config_name: String::new(),
            show_graph_cfg_save: false,
            graph_cfg_name_edit: String::new(),
            show_graph_display: false,
            graph_axis_dlg_is_sep: false,
            graph_axis_dlg_target: None,
            graph_axis_dlg_x: AxisDraft::default(),
            graph_axis_dlg_y: AxisDraft::default(),
            graph_axis_dlg_error: String::new(),
            graph_export_dialog: false,
            graph_export_sel: HashSet::new(),
            graph_export_range: 0,
            graph_export_path: String::new(),
            graph_export_msg: String::new(),
        }
    }
}

#[derive(Clone)]
struct LoadToast {
    title: String,
    lines: Vec<String>,
    error: bool,
    show_sources: bool,
    created: std::time::Instant,
    ttl: f32,
}

#[derive(Clone, Default)]
struct LoadProgress {
    stage: String,
    file_index: usize,
    file_count: usize,
    file_name: String,
    file_bytes_read: u64,
    file_bytes_done: u64,
    file_frames: usize,
    total_bytes: u64,
    total_bytes_done: u64,
    frames_total: usize,
    frames_merged: usize,
}

struct LoadJob {
    seq: u64,
    rx: std::sync::mpsc::Receiver<(u64, Result<LoadedLog, String>)>,
    progress: Arc<std::sync::Mutex<LoadProgress>>,
    cancel: Arc<AtomicBool>,
    started: std::time::Instant,
}

pub struct App {
    project: Project,
    project_path: Option<PathBuf>,
    dbs: HashMap<u8, Arc<Database>>,
    db_errors: HashMap<u8, String>,

    // new-bus form
    new_bus_name: String,
    new_bus_channel: u8,
    new_bus_kind: BusKind,
    new_bus_dbc: Option<PathBuf>,
    show_add_bus: bool,
    add_bus_error: String,
    show_cantp_dialog: bool,
    cantp_edit: Vec<CanTpDraft>,
    cantp_dialog_error: String,
    cantp_dirty: bool,
    cantp_analysis: TpAnalysis,

    log: Option<LoadedLog>,
    status: String,
    toast: Option<LoadToast>,
    load_job: Option<LoadJob>,
    load_seq: u64,

    desktops: Vec<DesktopState>,
    active_desktop: usize,
    desktop_rects: HashMap<usize, egui::Rect>,
    pending_layout: Option<(usize, WinLayout)>,
    deferred_layout: Option<(usize, WinLayout, u32)>,
    layout_of: HashMap<usize, WinLayout>,
    layout_area: HashMap<usize, (f32, f32)>,
    last_area: HashMap<usize, (f32, f32)>,
    pending_raise: Option<(usize, usize, u8)>,
    debug_layout_menu: bool,
    mdi_force: HashSet<(usize, usize)>,
    mdi_rects: HashMap<(usize, usize), egui::Rect>,

    extra_traces: [Option<TraceState>; MAX_TRACE_INSTANCES],
    extra_graphics: [Option<GraphicsState>; MAX_GRAPHICS_INSTANCES],

    show_log_sources: bool,
    show_converter: bool,
    show_about: bool,
    conv_input: String,
    conv_output: String,
    conv_format: ConvertFormat,
    conv_msg: String,
    conv_report: Option<ConvertReport>,

    filter_text: String,
    filter_text_edit: String,
    filter_dirty: bool,
    filter_id: String,
    filter_name: String,
    filter_len: String,
    filter_data: String,
    filter_time: String,
    filter_info: String,
    filter_sel: HashMap<TraceCol, HashSet<String>>,
    filter_col_q: HashMap<TraceCol, String>,
    col_value_cache: HashMap<TraceCol, Vec<ColCand>>,
    trace_col_popup: Option<TraceFilterPopup>,
    selected_row: Option<usize>,
    columns: TraceColumns,

    trace_mode: DisplayMode,
    trace_sort: Option<(TraceCol, bool)>,
    trace_widths: [f32; TRACE_COL_COUNT],
    jump_time: String,
    jump_row: Option<usize>,
    filtered: Vec<usize>,
    filter_all: bool,
    view_rows: Vec<usize>,
    view_dirty: bool,
    trace_scroll_offset: f64,
    trace_detail_height: f32,
    trace_time_window: Option<(f64, f64)>,
    trace_window_auto: bool,
    trace_window_locked: bool,
    trace_auto_window_rows: usize,
    show_time_window_dialog: bool,
    tw_start_edit: String,
    tw_end_edit: String,
    tw_threshold_edit: String,
    tw_msg: String,

    catalog: Vec<SignalInfo>,
    catalog_filter: String,
    catalog_visible: Vec<usize>,
    catalog_dirty: bool,
    selected_signals: Vec<SignalKey>,
    series: HashMap<SignalKey, Vec<(f64, f64)>>,
    series_range: HashMap<SignalKey, (f64, f64, f64, f64)>,
    series_dirty: bool,
    series_ver: u64,

    // graphics window state
    graph_hidden: HashSet<SignalKey>,
    graph_x_signal: Option<SignalKey>,
    graph_y_separate: bool,
    graph_show_values: bool,
    graph_zoom: Option<(f64, f64)>,
    graph_cursor_a: Option<f64>,
    graph_cursor_b: Option<f64>,
    graph_active_cursor: u8,
    graph_diff: bool,
    graph_drag_cursor: u8,
    graph_snap: GraphSnapCache,
    graph_readout_pos: egui::Vec2,
    graph_readout_size: egui::Vec2,
    graph_readout_visible: bool,
    graph_drag_readout: bool,
    graph_add_dialog: bool,
    graph_units: HashMap<SignalKey, String>,
    graph_y_scale: f64,
    graph_y_pan: f64,
    graph_hover_x: Option<f64>,
    graph_configs: Vec<GraphConfig>,
    graph_config_name: String,
    legacy_graph_configs: Vec<GraphConfig>,
    legacy_graph_config_name: Option<String>,
    show_graph_cfg_save: bool,
    graph_cfg_name_edit: String,
    graph_axis_font: f32,
    graph_legend_font: f32,
    graph_cols: GraphCols,
    graph_samples: HashMap<SignalKey, SampleStyle>,
    graph_line_width: f32,
    graph_axis_x: AxisFormat,
    graph_axis_y: AxisFormat,
    graph_signal_axes: HashMap<SignalKey, AxisPair>,
    graph_show_grid: bool,
    graph_x_per_subplot: bool,
    graph_sig_zoom: HashMap<SignalKey, (f64, f64)>,
    graph_sig_y_scale: HashMap<SignalKey, f64>,
    graph_sig_y_pan: HashMap<SignalKey, f64>,
    graph_drag_signal: Option<SignalKey>,
    graph_axis_dlg_is_sep: bool,
    graph_axis_dlg_target: Option<SignalKey>,
    graph_axis_dlg_x: AxisDraft,
    graph_axis_dlg_y: AxisDraft,
    graph_axis_dlg_error: String,
    graph_line_widths: HashMap<SignalKey, f32>,
    show_graph_display: bool,
    graph_export_dialog: bool,
    graph_export_sel: HashSet<SignalKey>,
    graph_export_range: u8,
    graph_export_path: String,
    graph_export_msg: String,
    detached_init: HashSet<usize>,
    detached_theme_resend: HashMap<usize, (u8, f64, f64)>,
    theme_resend_frames: u8,
    theme_resend_t: f64,
    detached_prev_rect: HashMap<usize, ([f32; 2], [f32; 2])>,
    mdi_layout_dirty: bool,
    rename_desktop_idx: Option<usize>,
    rename_desktop_text: String,
    ui_theme: UiTheme,

    time_format: TimeFormat,
    trace_expanded: HashSet<usize>,
    trace_expanded_view: Vec<(usize, f32)>,
    trace_preset: String,
    trace_presets: Vec<ColPreset>,
    show_preset_save: bool,
    preset_name_edit: String,
    shot_path: Option<PathBuf>,
    shot_frames: u32,
    shot_done: Arc<AtomicBool>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let saved = load_settings();
        set_theme_mode(saved.ui_theme);
        setup_fonts(&cc.egui_ctx);
        setup_theme(&cc.egui_ctx, saved.ui_theme);
        let mut desktops = saved.desktops.clone();
        let is_empty_desktop = |d: &DesktopState| {
            WIN_KINDS.iter().all(|k| {
                let w = &d.wins[k.idx()];
                !w.open && w.pos == k.default_rel() && w.size == k.default_size()
            })
        };
        while desktops.len() > 1 && desktops.len() - 1 != saved.active_desktop {
            let last = desktops.len() - 1;
            let d = &desktops[last];
            let default_name = format!("桌面 {}", last + 1);
            if is_empty_desktop(d) && !d.detached && d.name == default_name {
                desktops.pop();
            } else {
                break;
            }
        }
        if desktops.is_empty() {
            desktops.push(default_desktop(0));
        }
        for (di, d) in desktops.iter_mut().enumerate() {
            // 旧版设置每个桌面只有 4 个槽位（工程/Trace/Graphics/统计），迁移到新的 10 槽位
            if d.wins.len() == 4 {
                let old = std::mem::take(&mut d.wins);
                let mut wins: Vec<WinState> =
                    WIN_KINDS.iter().map(|k| WinState::closed(*k)).collect();
                wins[WinKind::Project.idx()] = old[0].clone();
                wins[WinKind::Trace(0).idx()] = old[1].clone();
                wins[WinKind::Graphics(0).idx()] = old[2].clone();
                wins[WinKind::Stats.idx()] = old[3].clone();
                d.wins = wins;
            }
            while d.wins.len() < WIN_KINDS.len() {
                let k = WIN_KINDS[d.wins.len()];
                d.wins.push(WinState::closed(k));
            }
            d.wins.truncate(WIN_KINDS.len());
            if d.name.trim().is_empty() {
                d.name = format!("桌面 {}", di + 1);
            }
        }
        let active_desktop = saved.active_desktop.min(desktops.len().saturating_sub(1));
        let mut extra_traces: [Option<TraceState>; MAX_TRACE_INSTANCES] = [None, None, None, None];
        let mut extra_graphics: [Option<GraphicsState>; MAX_GRAPHICS_INSTANCES] =
            [None, None, None, None];
        for d in &desktops {
            for k in WIN_KINDS {
                if d.wins.get(k.idx()).map(|w| w.open).unwrap_or(false) {
                    match k {
                        WinKind::Trace(n) if n > 0 => {
                            let slot = n as usize;
                            if slot < MAX_TRACE_INSTANCES
                                && extra_traces[slot].is_none()
                            {
                                extra_traces[slot] = Some(TraceState::fresh(0));
                            }
                        }
                        WinKind::Graphics(n) if n > 0 => {
                            let slot = n as usize;
                            if slot < MAX_GRAPHICS_INSTANCES
                                && extra_graphics[slot].is_none()
                            {
                                extra_graphics[slot] = Some(GraphicsState::default());
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        let mut trace_presets = saved.trace_presets.clone();
        for p in &mut trace_presets {
            if p.cols.len() == TRACE_COL_COUNT - 1 {
                p.cols.insert(TraceCol::Tp.idx(), false);
            }
        }
        Self {
            project: Project::default(),
            project_path: None,
            dbs: HashMap::new(),
            db_errors: HashMap::new(),
            new_bus_name: String::new(),
            new_bus_channel: 1,
            new_bus_kind: BusKind::CanFd,
            new_bus_dbc: None,
            show_add_bus: false,
            add_bus_error: String::new(),
            show_cantp_dialog: false,
            cantp_edit: Vec::new(),
            cantp_dialog_error: String::new(),
            cantp_dirty: true,
            cantp_analysis: TpAnalysis::default(),
            log: None,
            status: "就绪：新建/打开工程，配置总线并绑定 DBC，然后打开 ASC/BLF/PCAP 日志".into(),
            toast: None,
            load_job: None,
            load_seq: 0,
            desktops,
            active_desktop,
            desktop_rects: HashMap::new(),
            pending_layout: None,
            deferred_layout: None,
            layout_of: HashMap::new(),
            layout_area: HashMap::new(),
            last_area: HashMap::new(),
            pending_raise: None,
            debug_layout_menu: false,
            mdi_force: HashSet::new(),
            mdi_rects: HashMap::new(),
            extra_traces,
            extra_graphics,
            show_log_sources: false,
            show_converter: false,
            show_about: false,
            conv_input: String::new(),
            conv_output: String::new(),
            conv_format: ConvertFormat::Asc,
            conv_msg: String::new(),
            conv_report: None,
            filter_text: String::new(),
            filter_text_edit: String::new(),
            filter_dirty: false,
            filter_id: String::new(),
            filter_name: String::new(),
            filter_len: String::new(),
            filter_data: String::new(),
            filter_time: String::new(),
            filter_info: String::new(),
            filter_sel: HashMap::new(),
            filter_col_q: HashMap::new(),
            col_value_cache: HashMap::new(),
            trace_col_popup: None,
            selected_row: None,
            columns: TraceColumns::default(),
            trace_mode: DisplayMode::Sequential,
            trace_sort: Some((TraceCol::Time, true)),
            trace_widths: DEFAULT_TRACE_WIDTHS,
            jump_time: String::new(),
            jump_row: None,
            filtered: Vec::new(),
            filter_all: true,
            view_rows: Vec::new(),
            view_dirty: true,
            trace_scroll_offset: 0.0,
            trace_detail_height: DEFAULT_TRACE_DETAIL_H,
            trace_time_window: None,
            trace_window_auto: false,
            trace_window_locked: false,
            trace_auto_window_rows: saved
                .trace_auto_window_rows
                .clamp(1, 500_000_000),
            show_time_window_dialog: false,
            tw_start_edit: String::new(),
            tw_end_edit: String::new(),
            tw_threshold_edit: String::new(),
            tw_msg: String::new(),
            catalog: Vec::new(),
            catalog_filter: String::new(),
            catalog_visible: Vec::new(),
            catalog_dirty: true,
            selected_signals: Vec::new(),
            series: HashMap::new(),
            series_range: HashMap::new(),
            series_dirty: true,
            series_ver: 0,
            graph_hidden: HashSet::new(),
            graph_x_signal: None,
            graph_y_separate: false,
            graph_show_values: true,
            graph_zoom: None,
            graph_cursor_a: None,
            graph_cursor_b: None,
            graph_active_cursor: 1,
            graph_diff: false,
            graph_drag_cursor: 0,
            graph_snap: GraphSnapCache::default(),
            graph_readout_pos: egui::vec2(8.0, 20.0),
            graph_readout_size: egui::Vec2::ZERO,
            graph_readout_visible: false,
            graph_drag_readout: false,
            graph_add_dialog: false,
            graph_units: HashMap::new(),
            graph_y_scale: 1.0,
            graph_y_pan: 0.0,
            graph_hover_x: None,
            graph_configs: saved.graph_configs.clone(),
            graph_config_name: saved.graph_config.clone().unwrap_or_default(),
            legacy_graph_configs: saved.graph_configs.clone(),
            legacy_graph_config_name: saved.graph_config.clone(),
            show_graph_cfg_save: false,
            graph_cfg_name_edit: String::new(),
            graph_axis_font: saved.graph_axis_font.clamp(8.0, 24.0),
            graph_legend_font: saved.graph_legend_font.clamp(8.0, 24.0),
            graph_cols: saved.graph_cols,
            graph_samples: saved
                .graph_samples
                .iter()
                .filter(|(_, s)| *s != SampleStyle::None)
                .cloned()
                .collect(),
            graph_line_width: saved.graph_line_width.clamp(0.5, 6.0),
            graph_axis_x: {
                let mut x = saved.graph_axis_x.sanitized();
                if x.decimals.is_none() {
                    x.decimals = saved.graph_x_decimals.map(|d| d.min(6));
                }
                x
            },
            graph_axis_y: saved.graph_axis_y.sanitized(),
            graph_signal_axes: saved
                .graph_signal_axes
                .iter()
                .map(|(k, p)| {
                    (
                        k.clone(),
                        AxisPair {
                            x: p.x.sanitized(),
                            y: p.y.sanitized(),
                        },
                    )
                })
                .collect(),
            graph_show_grid: saved.graph_show_grid,
            graph_x_per_subplot: saved.graph_x_per_subplot,
            graph_sig_zoom: HashMap::new(),
            graph_sig_y_scale: HashMap::new(),
            graph_sig_y_pan: HashMap::new(),
            graph_drag_signal: None,
            graph_axis_dlg_is_sep: false,
            graph_axis_dlg_target: None,
            graph_axis_dlg_x: AxisDraft::default(),
            graph_axis_dlg_y: AxisDraft::default(),
            graph_axis_dlg_error: String::new(),
            graph_line_widths: saved
                .graph_line_widths
                .into_iter()
                .filter(|(_, w)| w.is_finite() && *w >= 0.5 && *w <= 6.0)
                .collect(),
            show_graph_display: false,
            graph_export_dialog: false,
            graph_export_sel: HashSet::new(),
            graph_export_range: 0,
            graph_export_path: String::new(),
            graph_export_msg: String::new(),
            detached_init: HashSet::new(),
            detached_theme_resend: HashMap::new(),
            theme_resend_frames: 0,
            theme_resend_t: -1.0,
            detached_prev_rect: HashMap::new(),
            mdi_layout_dirty: false,
            rename_desktop_idx: None,
            rename_desktop_text: String::new(),
            ui_theme: saved.ui_theme,
            time_format: saved.time_format.unwrap_or(TimeFormat::Relative),
            trace_expanded: HashSet::new(),
            trace_expanded_view: Vec::new(),
            trace_preset: saved.trace_preset.clone().unwrap_or_else(|| "CAN 默认".into()),
            trace_presets,
            show_preset_save: false,
            preset_name_edit: String::new(),
            shot_path: None,
            shot_frames: 0,
            shot_done: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn set_shot(&mut self, p: PathBuf) {
        self.shot_path = Some(p);
    }

    pub fn debug_set_view(&mut self, view: &str) {
        let cur = self.active_desktop;
        if let Some(d) = self.desktops.get_mut(cur) {
            for w in &mut d.wins {
                w.open = false;
            }
        }
        match view {
            "graphics" => self.open_window(WinKind::Graphics(0)),
            "stats" => self.open_window(WinKind::Stats),
            "project" => self.open_window(WinKind::Project),
            "all" => {
                for k in WIN_KINDS {
                    self.set_win_open(k, true);
                }
            }
            _ => self.open_window(WinKind::Trace(0)),
        }
    }

    pub fn debug_show_columns(&mut self, spec: &str) {
        if spec == "default" {
            self.columns = TraceColumns::default();
            return;
        }
        let norm = |s: &str| -> String {
            s.chars()
                .filter(|c| !c.is_whitespace())
                .flat_map(|c| c.to_lowercase())
                .collect()
        };
        let key = |s: &str| -> String {
            match norm(s).as_str() {
                "can" | "can默认" | "candefault" => "can默认".to_string(),
                other => other.to_string(),
            }
        };
        if let Some(name) = spec.strip_prefix("preset:") {
            let want = key(name);
            let found = builtin_col_presets()
                .into_iter()
                .chain(self.trace_presets.iter().cloned())
                .find(|p| key(&p.name) == want || (!want.is_empty() && norm(&p.name).contains(&norm(name))));
            if let Some(p) = found {
                self.apply_col_preset(&p);
            }
            return;
        }
        let k = key(spec);
        if let Some(p) = builtin_col_presets()
            .into_iter()
            .find(|p| key(&p.name) == k)
        {
            self.apply_col_preset(&p);
            return;
        }
        let want: Vec<&str> = spec
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        for col in TRACE_COLS {
            let on = want.iter().any(|w| w.eq_ignore_ascii_case(col.key()));
            col.set_visible(&mut self.columns, on);
        }
    }

    fn all_col_presets(&self) -> Vec<ColPreset> {
        let mut v = builtin_col_presets();
        v.extend(self.trace_presets.iter().cloned());
        v
    }

    fn apply_col_preset(&mut self, preset: &ColPreset) {
        for col in TRACE_COLS {
            col.set_visible(
                &mut self.columns,
                preset.cols.get(col.idx()).copied().unwrap_or(false),
            );
        }
        self.trace_preset = preset.name.clone();
        self.save_settings();
    }

    fn graph_configs_json(&self) -> Vec<serde_json::Value> {
        self.graph_configs
            .iter()
            .filter_map(|c| serde_json::to_value(c).ok())
            .collect()
    }

    fn persist_graph_configs_change(&mut self) {
        self.project.graph_configs = self.graph_configs_json();
        if let Some(path) = self.project_path.clone() {
            match self.project.save(&path) {
                Ok(_) => {
                    self.legacy_graph_configs.clear();
                    self.legacy_graph_config_name = None;
                    self.status = format!("曲线配置已保存到工程：{}", path.display());
                }
                Err(e) => {
                    self.status = e;
                }
            }
        } else {
            self.status = "曲线配置已保存（新建工程保存为 .clp 后写入工程文件）".into();
        }
        self.save_settings();
    }

    fn apply_graph_config(&mut self, cfg: &GraphConfig) {
        self.selected_signals = cfg.signals.clone();
        for key in &self.selected_signals {
            if !self.graph_units.contains_key(key) {
                if let Some(info) = self.catalog.iter().find(|i| i.key == *key) {
                    self.graph_units.insert(key.clone(), info.unit.clone());
                }
            }
        }
        self.graph_hidden.clear();
        self.graph_x_signal = cfg.x_signal.clone();
        self.graph_clear_views();
        self.graph_cursor_a = None;
        self.graph_cursor_b = None;
        self.graph_active_cursor = 1;
        self.graph_config_name = cfg.name.clone();
        self.graph_samples = cfg
            .samples
            .iter()
            .filter(|(_, s)| *s != SampleStyle::None)
            .cloned()
            .collect();
        self.series_dirty = true;
        self.save_settings();
    }

    fn current_graph_samples(&self) -> Vec<(SignalKey, SampleStyle)> {
        self.selected_signals
            .iter()
            .filter_map(|k| {
                self.graph_samples
                    .get(k)
                    .copied()
                    .filter(|s| *s != SampleStyle::None)
                    .map(|s| (k.clone(), s))
            })
            .collect()
    }

    pub fn save_settings(&self) {
        let st = Settings {
            trace_presets: self.trace_presets.clone(),
            graph_configs: self.legacy_graph_configs.clone(),
            time_format: Some(self.time_format),
            trace_preset: Some(self.trace_preset.clone()),
            graph_config: self.legacy_graph_config_name.clone(),
            desktops: self.desktops.clone(),
            active_desktop: self.active_desktop,
            graph_axis_font: self.graph_axis_font,
            graph_legend_font: self.graph_legend_font,
            graph_cols: self.graph_cols,
            graph_samples: self
                .graph_samples
                .iter()
                .filter(|(_, s)| **s != SampleStyle::None)
                .map(|(k, s)| (k.clone(), *s))
                .collect(),
            graph_line_width: self.graph_line_width,
            graph_x_decimals: self.graph_axis_x.decimals,
            graph_axis_x: self.graph_axis_x,
            graph_axis_y: self.graph_axis_y,
            graph_signal_axes: self
                .graph_signal_axes
                .iter()
                .map(|(k, p)| (k.clone(), *p))
                .collect(),
            graph_show_grid: self.graph_show_grid,
            graph_x_per_subplot: self.graph_x_per_subplot,
            graph_line_widths: self
                .graph_line_widths
                .iter()
                .map(|(k, w)| (k.clone(), *w))
                .collect(),
            trace_auto_window_rows: self.trace_auto_window_rows,
            ui_theme: self.ui_theme,
        };
        if let Ok(txt) = serde_json::to_string_pretty(&st) {
            let _ = std::fs::write(settings_path(), txt);
        }
    }

    pub fn debug_set_time_format(&mut self, spec: &str) {
        let s = spec.trim().to_lowercase();
        self.time_format = if s == "abs" || s == "absolute" || s.contains("绝对") || s == "datetime" {
            TimeFormat::Absolute
        } else {
            TimeFormat::Relative
        };
    }

    pub fn debug_expand(&mut self, spec: &str) {
        if self.filter_dirty {
            self.rebuild_filter();
        }
        if self.view_dirty {
            self.rebuild_view();
        }
        for part in spec.split(',') {
            if let Ok(pos) = part.trim().parse::<usize>() {
                if let Some(&fi) = self.view_rows.get(pos) {
                    self.trace_expanded.insert(fi);
                }
            }
        }
        self.rebuild_expanded_view();
    }

    pub fn debug_set_theme(&mut self, ctx: &egui::Context, spec: &str) {
        let s = spec.trim().to_lowercase();
        let theme = if s == "light" || s == "浅色" {
            UiTheme::Light
        } else if s == "dark" || s == "深色" {
            UiTheme::Dark
        } else {
            return;
        };
        set_theme_mode(theme);
        self.ui_theme = theme;
        setup_theme(ctx, theme);
        self.save_settings();
    }

    pub fn debug_set_desktop(&mut self, spec: &str) {
        let s = spec.trim();
        let (num, detach) = match s.strip_suffix('d') {
            Some(v) => (v, true),
            None => (s, false),
        };
        if let Ok(n) = num.parse::<usize>() {
            if n >= 1 {
                while self.desktops.len() < n {
                    let i = self.desktops.len();
                    self.desktops.push(default_desktop(i));
                }
                if detach {
                    self.detach_desktop(n - 1);
                } else {
                    self.active_desktop = n - 1;
                    self.save_settings();
                }
            }
        }
    }

    pub fn debug_set_layout(&mut self, spec: &str) {
        let s = spec.trim().to_lowercase();
        let layout = match s.as_str() {
            "side" | "sidebyside" | "左右" | "左右分屏" => WinLayout::SideBySide,
            "stack" | "stacked" | "上下" | "上下分屏" => WinLayout::Stacked,
            "mainleft" | "左主右辅" => WinLayout::MainLeft,
            "maintop" | "上主下辅" => WinLayout::MainTop,
            "grid" | "四宫格" => WinLayout::Grid,
            "single" | "单窗铺满" => WinLayout::Single,
            "cascade" | "层叠" => WinLayout::Cascade,
            _ => return,
        };
        self.pending_layout = Some((self.active_desktop, layout));
    }

    pub fn debug_set_windows(&mut self, spec: &str) {
        let cur = self.active_desktop;
        let keys: Vec<String> = spec
            .split(',')
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        let all = keys.iter().any(|k| k == "all");
        let none = keys.iter().any(|k| k == "none");
        for kind in WIN_KINDS {
            let on = if all {
                true
            } else if none {
                false
            } else {
                keys.iter().any(|k| match k.as_str() {
                    "project" | "p" => kind == WinKind::Project,
                    "trace" | "t" | "t1" | "trace1" => kind == WinKind::Trace(0),
                    "t2" | "trace2" => kind == WinKind::Trace(1),
                    "t3" | "trace3" => kind == WinKind::Trace(2),
                    "t4" | "trace4" => kind == WinKind::Trace(3),
                    "graphics" | "g" | "g1" | "graphics1" => kind == WinKind::Graphics(0),
                    "g2" | "graphics2" => kind == WinKind::Graphics(1),
                    "g3" | "graphics3" => kind == WinKind::Graphics(2),
                    "g4" | "graphics4" => kind == WinKind::Graphics(3),
                    "stats" | "s" => kind == WinKind::Stats,
                    _ => false,
                })
            };
            if on {
                self.ensure_instance(kind);
            }
            if let Some(w) = self
                .desktops
                .get_mut(cur)
                .and_then(|d| d.wins.get_mut(kind.idx()))
            {
                w.open = on;
                if on {
                    self.mdi_force.insert((cur, kind.idx()));
                }
            }
        }
        self.save_settings();
    }

    pub fn debug_show_layout_menu(&mut self) {
        self.debug_layout_menu = true;
    }

    // 测试用：把 --layout 推迟到第 N 帧再应用，模拟窗口已显示一段时间后点「布局」菜单
    pub fn debug_set_layout_delay(&mut self, frames: u32) {
        if let Some((desk, layout)) = self.pending_layout.take() {
            self.deferred_layout = Some((desk, layout, frames));
        }
    }

    fn apply_theme(&mut self, ctx: &egui::Context, theme: UiTheme) {
        set_theme_mode(theme);
        self.ui_theme = theme;
        setup_theme(ctx, theme);
        self.save_settings();
        ctx.request_repaint();
    }

    fn find_dbc_editor() -> Option<PathBuf> {
        let mut candidates: Vec<PathBuf> = Vec::new();
        for name in ["DBC_Editor.exe", "rustdb-editor.exe"] {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    candidates.push(dir.join(name));
                    if let Some(ws) = dir.parent().and_then(|p| p.parent()) {
                        candidates.push(ws.join(name));
                    }
                }
            }
        if let Ok(cwd) = std::env::current_dir() {
            for anc in cwd.ancestors() {
                candidates.push(anc.join(name));
            }
        }
    }
        candidates.into_iter().find(|p| p.is_file())
    }

    fn open_dbc_editor(&mut self, dbc: Option<PathBuf>) {
        let Some(exe) = Self::find_dbc_editor() else {
            self.status =
                "未找到 DBC_Editor.exe，请将 DBC_Editor 放在 canlog-studio 同目录".into();
            return;
        };
        if let Some(p) = &dbc {
            if !p.is_file() {
                self.status = format!("DBC 文件不存在: {}", p.display());
                return;
            }
        }
        let mut cmd = std::process::Command::new(&exe);
        if let Some(p) = &dbc {
            cmd.arg(p);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        match cmd.spawn() {
            Ok(_) => {
                self.status = match &dbc {
                    Some(p) => format!("已用 DBC Editor 打开 {}", p.display()),
                    None => "已启动 DBC Editor".into(),
                };
            }
            Err(e) => {
                self.status = format!("启动 DBC Editor 失败: {e}");
            }
        }
    }

    fn trace_menu_body(&mut self, ui: &mut egui::Ui, desk: usize) {
        let desk_wins = self
            .desktops
            .get(desk)
            .map(|d| d.wins.clone())
            .unwrap_or_default();
        let mut toggle: Option<(WinKind, bool)> = None;
        let mut remove: Option<WinKind> = None;
        let mut add = false;
        for slot in 0..MAX_TRACE_INSTANCES {
            let kind = WinKind::Trace(slot as u8);
            if !self.instance_exists(kind) {
                continue;
            }
            let on = desk_wins.get(kind.idx()).map(|w| w.open).unwrap_or(false);
            ui.horizontal(|ui| {
                let mut v = on;
                if ui
                    .checkbox(&mut v, format!("{} 报文", kind.short_label()))
                    .changed()
                {
                    toggle = Some((kind, v));
                }
                if slot > 0 && !self.instance_attached_anywhere(kind) && ui.small_button("移除").clicked()
                {
                    remove = Some(kind);
                }
            });
        }
        ui.separator();
        let can_add = self.trace_instance_count() < MAX_TRACE_INSTANCES;
        if ui
            .add_enabled(can_add, egui::Button::new("+ 添加 Trace 窗口"))
            .on_disabled_hover_text(format!("最多 {MAX_TRACE_INSTANCES} 个 Trace 窗口"))
            .clicked()
        {
            add = true;
        }
        if add {
            ui.close();
            self.add_trace_instance(desk);
            return;
        }
        if let Some(k) = remove {
            self.remove_instance(k);
        }
        if let Some((k, on)) = toggle {
            self.set_win_open_at(desk, k, on);
        }
    }

    fn graphics_menu_body(&mut self, ui: &mut egui::Ui, desk: usize) {
        let desk_wins = self
            .desktops
            .get(desk)
            .map(|d| d.wins.clone())
            .unwrap_or_default();
        let mut toggle: Option<(WinKind, bool)> = None;
        let mut remove: Option<WinKind> = None;
        let mut add = false;
        for slot in 0..MAX_GRAPHICS_INSTANCES {
            let kind = WinKind::Graphics(slot as u8);
            if !self.instance_exists(kind) {
                continue;
            }
            let on = desk_wins.get(kind.idx()).map(|w| w.open).unwrap_or(false);
            ui.horizontal(|ui| {
                let mut v = on;
                if ui
                    .checkbox(&mut v, format!("{} 曲线", kind.short_label()))
                    .changed()
                {
                    toggle = Some((kind, v));
                }
                if slot > 0 && !self.instance_attached_anywhere(kind) && ui.small_button("移除").clicked()
                {
                    remove = Some(kind);
                }
            });
        }
        ui.separator();
        let can_add = self.graphics_instance_count() < MAX_GRAPHICS_INSTANCES;
        if ui
            .add_enabled(can_add, egui::Button::new("+ 添加 Graphics 窗口"))
            .on_disabled_hover_text(format!(
                "最多 {MAX_GRAPHICS_INSTANCES} 个 Graphics 窗口"
            ))
            .clicked()
        {
            add = true;
        }
        if add {
            ui.close();
            self.add_graphics_instance(desk);
            return;
        }
        if let Some(k) = remove {
            self.remove_instance(k);
        }
        if let Some((k, on)) = toggle {
            self.set_win_open_at(desk, k, on);
        }
    }

    fn set_win_open(&mut self, kind: WinKind, on: bool) {
        let cur = self.active_desktop;
        self.set_win_open_at(cur, kind, on);
    }

    fn ensure_instance(&mut self, kind: WinKind) {
        match kind {
            WinKind::Trace(n) if n > 0 => {
                let slot = n as usize;
                if slot < MAX_TRACE_INSTANCES && self.extra_traces[slot].is_none() {
                    let frames = self.log.as_ref().map(|l| l.frames.len()).unwrap_or(0);
                    self.extra_traces[slot] = Some(TraceState::fresh(frames));
                }
            }
            WinKind::Graphics(n) if n > 0 => {
                let slot = n as usize;
                if slot < MAX_GRAPHICS_INSTANCES && self.extra_graphics[slot].is_none() {
                    self.extra_graphics[slot] = Some(GraphicsState::default());
                }
            }
            _ => {}
        }
    }

    fn instance_exists(&self, kind: WinKind) -> bool {
        match kind {
            WinKind::Trace(n) => {
                n == 0
                    || (n as usize) < MAX_TRACE_INSTANCES
                        && self.extra_traces[n as usize].is_some()
            }
            WinKind::Graphics(n) => {
                n == 0
                    || (n as usize) < MAX_GRAPHICS_INSTANCES
                        && self.extra_graphics[n as usize].is_some()
            }
            _ => true,
        }
    }

    fn available_kinds(&self) -> Vec<WinKind> {
        let mut out = vec![WinKind::Project];
        for k in WIN_KINDS {
            if matches!(k, WinKind::Trace(_)) && self.instance_exists(k) {
                out.push(k);
            }
        }
        for k in WIN_KINDS {
            if matches!(k, WinKind::Graphics(_)) && self.instance_exists(k) {
                out.push(k);
            }
        }
        out.push(WinKind::Stats);
        out
    }

    fn instance_attached_anywhere(&self, kind: WinKind) -> bool {
        self.desktops.iter().any(|d| {
            d.wins
                .get(kind.idx())
                .map(|w| w.open)
                .unwrap_or(false)
        })
    }

    fn trace_instance_count(&self) -> usize {
        (0..MAX_TRACE_INSTANCES)
            .filter(|&s| s == 0 || self.extra_traces[s].is_some())
            .count()
    }

    fn graphics_instance_count(&self) -> usize {
        (0..MAX_GRAPHICS_INSTANCES)
            .filter(|&s| s == 0 || self.extra_graphics[s].is_some())
            .count()
    }

    fn add_trace_instance(&mut self, desk: usize) {
        for slot in 1..MAX_TRACE_INSTANCES {
            if self.extra_traces[slot].is_none() {
                let frames = self.log.as_ref().map(|l| l.frames.len()).unwrap_or(0);
                self.extra_traces[slot] = Some(TraceState::fresh(frames));
                let kind = WinKind::Trace(slot as u8);
                self.set_win_open_at(desk, kind, true);
                self.status = format!("已添加 Trace {} 窗口", slot + 1);
                return;
            }
        }
        self.status = format!("最多支持 {MAX_TRACE_INSTANCES} 个 Trace 窗口");
    }

    fn add_graphics_instance(&mut self, desk: usize) {
        for slot in 1..MAX_GRAPHICS_INSTANCES {
            if self.extra_graphics[slot].is_none() {
                self.extra_graphics[slot] = Some(GraphicsState::default());
                let kind = WinKind::Graphics(slot as u8);
                self.set_win_open_at(desk, kind, true);
                self.status = format!("已添加 Graphics {} 窗口", slot + 1);
                return;
            }
        }
        self.status = format!("最多支持 {MAX_GRAPHICS_INSTANCES} 个 Graphics 窗口");
    }

    fn remove_instance(&mut self, kind: WinKind) {
        if self.instance_attached_anywhere(kind) {
            self.status = format!("{} 仍接入其他桌面，先在所有桌面关闭后再移除", kind.short_label());
            return;
        }
        match kind {
            WinKind::Trace(n) if n > 0 => {
                let slot = n as usize;
                if slot < MAX_TRACE_INSTANCES {
                    self.extra_traces[slot] = None;
                }
            }
            WinKind::Graphics(n) if n > 0 => {
                let slot = n as usize;
                if slot < MAX_GRAPHICS_INSTANCES {
                    self.extra_graphics[slot] = None;
                    self.series_dirty = true;
                }
            }
            _ => return,
        }
        for d in self.desktops.iter_mut() {
            if let Some(w) = d.wins.get_mut(kind.idx()) {
                *w = WinState::closed(kind);
            }
        }
        self.status = format!("已移除 {}", kind.short_label());
        self.save_settings();
    }

    fn add_desktop(&mut self) {
        if self.desktops.len() >= MAX_DESKTOPS {
            self.status = format!("最多支持 {MAX_DESKTOPS} 个桌面");
            return;
        }
        let i = self.desktops.len();
        let mut def = default_desktop(i);
        let used: HashSet<String> = self.desktops.iter().map(|d| d.name.clone()).collect();
        let mut k = 1usize;
        while used.contains(&format!("桌面 {k}")) {
            k += 1;
        }
        def.name = format!("桌面 {k}");
        self.desktops.push(def);
        self.active_desktop = i;
        self.save_settings();
    }

    fn close_desktop(&mut self, idx: usize) {
        if self.desktops.len() <= 1 || idx >= self.desktops.len() {
            self.status = "至少需要保留一个桌面".into();
            return;
        }
        let removed_name = self.desktops[idx].name.clone();
        self.desktops.remove(idx);
        let remap = |k: usize| -> Option<usize> {
            if k == idx {
                None
            } else if k > idx {
                Some(k - 1)
            } else {
                Some(k)
            }
        };
        self.desktop_rects = self
            .desktop_rects
            .drain()
            .filter_map(|(k, v)| remap(k).map(|nk| (nk, v)))
            .collect();
        self.layout_of = self
            .layout_of
            .drain()
            .filter_map(|(k, v)| remap(k).map(|nk| (nk, v)))
            .collect();
        self.layout_area = self
            .layout_area
            .drain()
            .filter_map(|(k, v)| remap(k).map(|nk| (nk, v)))
            .collect();
        self.last_area = self
            .last_area
            .drain()
            .filter_map(|(k, v)| remap(k).map(|nk| (nk, v)))
            .collect();
        self.detached_init = self
            .detached_init
            .iter()
            .filter_map(|&k| remap(k))
            .collect();
        self.detached_theme_resend = self
            .detached_theme_resend
            .drain()
            .filter_map(|(k, v)| remap(k).map(|nk| (nk, v)))
            .collect();
        self.detached_prev_rect = self
            .detached_prev_rect
            .drain()
            .filter_map(|(k, v)| remap(k).map(|nk| (nk, v)))
            .collect();
        self.mdi_force = self
            .mdi_force
            .iter()
            .filter_map(|&(d, w)| remap(d).map(|nd| (nd, w)))
            .collect();
        self.pending_layout = self
            .pending_layout
            .take()
            .and_then(|(d, l)| remap(d).map(|nd| (nd, l)));
        self.deferred_layout = self
            .deferred_layout
            .take()
            .and_then(|(d, l, n)| remap(d).map(|nd| (nd, l, n)));
        self.pending_raise = self
            .pending_raise
            .take()
            .and_then(|(d, w, n)| remap(d).map(|nd| (nd, w, n)));
        self.rename_desktop_idx = self.rename_desktop_idx.and_then(remap);
        if let Some(ad) = self.rename_desktop_idx {
            if ad >= self.desktops.len() {
                self.rename_desktop_idx = None;
            }
        }
        let new_active = if self.active_desktop == idx {
            self.desktops
                .iter()
                .enumerate()
                .find(|(_, d)| !d.detached)
                .map(|(i, _)| i)
                .unwrap_or_else(|| idx.min(self.desktops.len() - 1))
        } else if self.active_desktop > idx {
            self.active_desktop - 1
        } else {
            self.active_desktop
        };
        self.active_desktop = new_active;
        self.status = format!("已关闭桌面“{removed_name}”");
        self.save_settings();
    }

    fn set_win_open_at(&mut self, desk: usize, kind: WinKind, on: bool) {
        if on {
            self.ensure_instance(kind);
        }
        let mut toggled = false;
        if let Some(d) = self.desktops.get_mut(desk) {
            if let Some(w) = d.wins.get_mut(kind.idx()) {
                if on && !w.open {
                    w.open = true;
                    self.mdi_force.insert((desk, kind.idx()));
                    self.pending_raise = Some((desk, kind.idx(), 3));
                    toggled = true;
                } else if !on {
                    w.open = false;
                    toggled = true;
                }
            }
        }
        if toggled {
            if let Some(&layout) = self.layout_of.get(&desk) {
                self.apply_desktop_layout_for(desk, layout, false, true);
                self.pending_raise = Some((desk, kind.idx(), 3));
            }
        }
        self.save_settings();
    }

    fn detach_desktop(&mut self, idx: usize) {
        if let Some(d) = self.desktops.get_mut(idx) {
            d.detached = true;
        }
        self.detached_init.remove(&idx);
        self.detached_theme_resend.remove(&idx);
        self.detached_prev_rect.remove(&idx);
        if self.active_desktop == idx {
            if let Some(j) = self
                .desktops
                .iter()
                .enumerate()
                .find(|(i, d)| *i != idx && !d.detached)
                .map(|(i, _)| i)
            {
                self.active_desktop = j;
            }
        }
        self.save_settings();
    }

    fn dock_desktop(&mut self, idx: usize) {
        if let Some(d) = self.desktops.get_mut(idx) {
            d.detached = false;
        }
        self.detached_init.remove(&idx);
        self.detached_theme_resend.remove(&idx);
        self.detached_prev_rect.remove(&idx);
        if idx < self.desktops.len() {
            self.active_desktop = idx;
        }
        self.save_settings();
    }

    fn open_window(&mut self, kind: WinKind) {
        self.set_win_open(kind, true);
    }

    fn take_trace_work(&mut self) -> TraceState {
        TraceState {
            filter_text: std::mem::take(&mut self.filter_text),
            filter_text_edit: std::mem::take(&mut self.filter_text_edit),
            filter_dirty: std::mem::replace(&mut self.filter_dirty, false),
            filter_id: std::mem::take(&mut self.filter_id),
            filter_name: std::mem::take(&mut self.filter_name),
            filter_len: std::mem::take(&mut self.filter_len),
            filter_data: std::mem::take(&mut self.filter_data),
            filter_time: std::mem::take(&mut self.filter_time),
            filter_info: std::mem::take(&mut self.filter_info),
            filter_sel: std::mem::take(&mut self.filter_sel),
            filter_col_q: std::mem::take(&mut self.filter_col_q),
            col_value_cache: std::mem::take(&mut self.col_value_cache),
            trace_col_popup: self.trace_col_popup.take(),
            selected_row: self.selected_row.take(),
            columns: std::mem::replace(&mut self.columns, TraceColumns::default()),
            trace_mode: std::mem::replace(&mut self.trace_mode, DisplayMode::Sequential),
            trace_sort: self.trace_sort.take(),
            trace_widths: std::mem::replace(&mut self.trace_widths, DEFAULT_TRACE_WIDTHS),
            jump_time: std::mem::take(&mut self.jump_time),
            jump_row: self.jump_row.take(),
            filtered: std::mem::take(&mut self.filtered),
            filter_all: std::mem::replace(&mut self.filter_all, true),
            view_rows: std::mem::take(&mut self.view_rows),
            view_dirty: std::mem::replace(&mut self.view_dirty, true),
            trace_expanded: std::mem::take(&mut self.trace_expanded),
            trace_expanded_view: std::mem::take(&mut self.trace_expanded_view),
            trace_scroll_offset: std::mem::replace(&mut self.trace_scroll_offset, 0.0),
            trace_detail_height: std::mem::replace(&mut self.trace_detail_height, DEFAULT_TRACE_DETAIL_H),
            trace_time_window: self.trace_time_window.take(),
            trace_window_auto: std::mem::replace(&mut self.trace_window_auto, false),
            trace_window_locked: std::mem::replace(&mut self.trace_window_locked, false),
            show_time_window_dialog: std::mem::replace(
                &mut self.show_time_window_dialog,
                false,
            ),
            tw_start_edit: std::mem::take(&mut self.tw_start_edit),
            tw_end_edit: std::mem::take(&mut self.tw_end_edit),
            tw_threshold_edit: std::mem::take(&mut self.tw_threshold_edit),
            tw_msg: std::mem::take(&mut self.tw_msg),
            show_preset_save: std::mem::replace(&mut self.show_preset_save, false),
            preset_name_edit: std::mem::take(&mut self.preset_name_edit),
        }
    }

    fn put_trace_work(&mut self, st: TraceState) {
        self.filter_text = st.filter_text;
        self.filter_text_edit = st.filter_text_edit;
        self.filter_dirty = st.filter_dirty;
        self.filter_id = st.filter_id;
        self.filter_name = st.filter_name;
        self.filter_len = st.filter_len;
        self.filter_data = st.filter_data;
        self.filter_time = st.filter_time;
        self.filter_info = st.filter_info;
        self.filter_sel = st.filter_sel;
        self.filter_col_q = st.filter_col_q;
        self.col_value_cache = st.col_value_cache;
        self.trace_col_popup = st.trace_col_popup;
        self.selected_row = st.selected_row;
        self.columns = st.columns;
        self.trace_mode = st.trace_mode;
        self.trace_sort = st.trace_sort;
        self.trace_widths = st.trace_widths;
        self.jump_time = st.jump_time;
        self.jump_row = st.jump_row;
        self.filtered = st.filtered;
        self.filter_all = st.filter_all;
        self.view_rows = st.view_rows;
        self.view_dirty = st.view_dirty;
        self.trace_expanded = st.trace_expanded;
        self.trace_expanded_view = st.trace_expanded_view;
        self.trace_scroll_offset = st.trace_scroll_offset;
        self.trace_detail_height = st.trace_detail_height;
        self.trace_time_window = st.trace_time_window;
        self.trace_window_auto = st.trace_window_auto;
        self.trace_window_locked = st.trace_window_locked;
        self.show_time_window_dialog = st.show_time_window_dialog;
        self.tw_start_edit = st.tw_start_edit;
        self.tw_end_edit = st.tw_end_edit;
        self.tw_threshold_edit = st.tw_threshold_edit;
        self.tw_msg = st.tw_msg;
        self.show_preset_save = st.show_preset_save;
        self.preset_name_edit = st.preset_name_edit;
    }

    fn render_trace_backend(&mut self, ui: &mut egui::Ui, slot: usize) {
        if slot == 0 {
            self.trace_window(ui);
            return;
        }
        let saved = self.take_trace_work();
        let st = self.extra_traces[slot].take().unwrap_or_default();
        self.put_trace_work(st);
        self.trace_window(ui);
        self.extra_traces[slot] = Some(self.take_trace_work());
        self.put_trace_work(saved);
    }

    fn take_graphics_work(&mut self) -> GraphicsState {
        GraphicsState {
            catalog_filter: std::mem::take(&mut self.catalog_filter),
            catalog_visible: std::mem::take(&mut self.catalog_visible),
            catalog_dirty: std::mem::replace(&mut self.catalog_dirty, true),
            selected_signals: std::mem::take(&mut self.selected_signals),
            graph_hidden: std::mem::take(&mut self.graph_hidden),
            graph_x_signal: self.graph_x_signal.take(),
            graph_y_separate: std::mem::replace(&mut self.graph_y_separate, false),
            graph_show_values: std::mem::replace(&mut self.graph_show_values, true),
            graph_zoom: self.graph_zoom.take(),
            graph_cursor_a: self.graph_cursor_a.take(),
            graph_cursor_b: self.graph_cursor_b.take(),
            graph_active_cursor: std::mem::replace(&mut self.graph_active_cursor, 1),
            graph_diff: std::mem::replace(&mut self.graph_diff, false),
            graph_drag_cursor: std::mem::replace(&mut self.graph_drag_cursor, 0),
            graph_snap: std::mem::take(&mut self.graph_snap),
            graph_readout_pos: std::mem::replace(
                &mut self.graph_readout_pos,
                egui::vec2(8.0, 20.0),
            ),
            graph_readout_size: std::mem::replace(
                &mut self.graph_readout_size,
                egui::Vec2::ZERO,
            ),
            graph_readout_visible: std::mem::replace(&mut self.graph_readout_visible, false),
            graph_drag_readout: std::mem::replace(&mut self.graph_drag_readout, false),
            graph_add_dialog: std::mem::replace(&mut self.graph_add_dialog, false),
            graph_units: std::mem::take(&mut self.graph_units),
            graph_y_scale: std::mem::replace(&mut self.graph_y_scale, 1.0),
            graph_y_pan: std::mem::replace(&mut self.graph_y_pan, 0.0),
            graph_sig_zoom: std::mem::take(&mut self.graph_sig_zoom),
            graph_sig_y_scale: std::mem::take(&mut self.graph_sig_y_scale),
            graph_sig_y_pan: std::mem::take(&mut self.graph_sig_y_pan),
            graph_drag_signal: self.graph_drag_signal.take(),
            graph_hover_x: self.graph_hover_x.take(),
            graph_config_name: std::mem::take(&mut self.graph_config_name),
            show_graph_cfg_save: std::mem::replace(&mut self.show_graph_cfg_save, false),
            graph_cfg_name_edit: std::mem::take(&mut self.graph_cfg_name_edit),
            show_graph_display: std::mem::replace(&mut self.show_graph_display, false),
            graph_axis_dlg_is_sep: std::mem::replace(&mut self.graph_axis_dlg_is_sep, false),
            graph_axis_dlg_target: self.graph_axis_dlg_target.take(),
            graph_axis_dlg_x: std::mem::take(&mut self.graph_axis_dlg_x),
            graph_axis_dlg_y: std::mem::take(&mut self.graph_axis_dlg_y),
            graph_axis_dlg_error: std::mem::take(&mut self.graph_axis_dlg_error),
            graph_export_dialog: std::mem::replace(&mut self.graph_export_dialog, false),
            graph_export_sel: std::mem::take(&mut self.graph_export_sel),
            graph_export_range: std::mem::replace(&mut self.graph_export_range, 0),
            graph_export_path: std::mem::take(&mut self.graph_export_path),
            graph_export_msg: std::mem::take(&mut self.graph_export_msg),
        }
    }

    fn put_graphics_work(&mut self, st: GraphicsState) {
        self.catalog_filter = st.catalog_filter;
        self.catalog_visible = st.catalog_visible;
        self.catalog_dirty = st.catalog_dirty;
        self.selected_signals = st.selected_signals;
        self.graph_hidden = st.graph_hidden;
        self.graph_x_signal = st.graph_x_signal;
        self.graph_y_separate = st.graph_y_separate;
        self.graph_show_values = st.graph_show_values;
        self.graph_zoom = st.graph_zoom;
        self.graph_cursor_a = st.graph_cursor_a;
        self.graph_cursor_b = st.graph_cursor_b;
        self.graph_active_cursor = st.graph_active_cursor;
        self.graph_diff = st.graph_diff;
        self.graph_drag_cursor = st.graph_drag_cursor;
        self.graph_snap = st.graph_snap;
        self.graph_readout_pos = st.graph_readout_pos;
        self.graph_readout_size = st.graph_readout_size;
        self.graph_readout_visible = st.graph_readout_visible;
        self.graph_drag_readout = st.graph_drag_readout;
        self.graph_add_dialog = st.graph_add_dialog;
        self.graph_units = st.graph_units;
        self.graph_y_scale = st.graph_y_scale;
        self.graph_y_pan = st.graph_y_pan;
        self.graph_sig_zoom = st.graph_sig_zoom;
        self.graph_sig_y_scale = st.graph_sig_y_scale;
        self.graph_sig_y_pan = st.graph_sig_y_pan;
        self.graph_drag_signal = st.graph_drag_signal;
        self.graph_hover_x = st.graph_hover_x;
        self.graph_config_name = st.graph_config_name;
        self.show_graph_cfg_save = st.show_graph_cfg_save;
        self.graph_cfg_name_edit = st.graph_cfg_name_edit;
        self.show_graph_display = st.show_graph_display;
        self.graph_axis_dlg_is_sep = st.graph_axis_dlg_is_sep;
        self.graph_axis_dlg_target = st.graph_axis_dlg_target;
        self.graph_axis_dlg_x = st.graph_axis_dlg_x;
        self.graph_axis_dlg_y = st.graph_axis_dlg_y;
        self.graph_axis_dlg_error = st.graph_axis_dlg_error;
        self.graph_export_dialog = st.graph_export_dialog;
        self.graph_export_sel = st.graph_export_sel;
        self.graph_export_range = st.graph_export_range;
        self.graph_export_path = st.graph_export_path;
        self.graph_export_msg = st.graph_export_msg;
    }

    fn render_graphics_backend(&mut self, ui: &mut egui::Ui, slot: usize) {
        if slot == 0 {
            self.graphics_window(ui);
            return;
        }
        // 渲染其他 Graphics 后台时，把后台 0（工作字段）暂存到 extra_graphics[0]，
        // 这样 recompute_series 能同时看到全部后台当前选中的信号。
        let saved = self.take_graphics_work();
        self.extra_graphics[0] = Some(saved);
        let st = self.extra_graphics[slot].take().unwrap_or_default();
        self.put_graphics_work(st);
        self.graphics_window(ui);
        self.extra_graphics[slot] = Some(self.take_graphics_work());
        if let Some(b0) = self.extra_graphics[0].take() {
            self.put_graphics_work(b0);
        }
    }

    fn desktop_size(&self, desk: usize) -> egui::Vec2 {
        if let Some(r) = self.desktop_rects.get(&desk) {
            if r.width() > 100.0 && r.height() > 60.0 {
                return r.size();
            }
        }
        if let Some(d) = self.desktops.get(desk) {
            if d.detached {
                if let Some(sz) = d.detached_size {
                    return egui::vec2(sz[0].max(600.0), sz[1].max(400.0));
                }
                return egui::vec2(1100.0, 720.0);
            }
        }
        egui::vec2(1200.0, 700.0)
    }

    fn arrange_desktop(&mut self, tile: bool) {
        let cur = self.active_desktop;
        let (aw, ah) = (self.desktop_size(cur).x, self.desktop_size(cur).y);
        let opens: Vec<usize> = WIN_KINDS
            .iter()
            .filter(|k| {
                self.desktops
                    .get(cur)
                    .and_then(|d| d.wins.get(k.idx()))
                    .map(|w| w.open)
                    .unwrap_or(false)
            })
            .map(|k| k.idx())
            .collect();
        let n = opens.len();
        for (j, idx) in opens.iter().enumerate() {
            if tile {
                let cols = match n {
                    0 | 1 => 1,
                    2..=4 => 2,
                    5 | 6 => 3,
                    7 | 8 => 4,
                    _ => 3,
                };
                let rows = ((n + cols - 1) / cols).max(1);
                let c = j % cols;
                let r = j / cols;
                let cw = aw / cols as f32;
                let ch = ah / rows as f32;
                if let Some(w) = self.desktops[cur].wins.get_mut(*idx) {
                    w.pos = [(c as f32 * cw + 4.0).max(0.0), (r as f32 * ch + 4.0).max(0.0)];
                    w.size = [(cw - 8.0).max(320.0), (ch - 8.0).max(200.0)];
                }
            } else {
                let off = j as f32 * 30.0;
                if let Some(w) = self.desktops[cur].wins.get_mut(*idx) {
                    w.pos = [12.0 + off, 12.0 + off];
                    w.size = [
                        (aw - off - 24.0).clamp(320.0, (aw * 0.62).max(420.0)),
                        (ah - off - 24.0).max(240.0),
                    ];
                }
            }
            self.mdi_force.insert((cur, *idx));
        }
        self.save_settings();
    }

    fn apply_desktop_layout_for(
        &mut self,
        cur: usize,
        layout: WinLayout,
        announce: bool,
        persist: bool,
    ) {
        let area_sz = self.desktop_size(cur);
        let aw = area_sz.x;
        let ah = area_sz.y;
        let opens: Vec<usize> = WIN_KINDS
            .iter()
            .filter(|k| {
                self.desktops
                    .get(cur)
                    .and_then(|d| d.wins.get(k.idx()))
                    .map(|w| w.open)
                    .unwrap_or(false)
            })
            .map(|k| k.idx())
            .collect();
        let n = opens.len();
        if n == 0 {
            self.layout_of.remove(&cur);
            self.layout_area.remove(&cur);
            return;
        }
        let m = 6.0f32;
        let g = 6.0f32;
        let x0 = m;
        let y0 = m;
        let w = (aw - 2.0 * m).max(300.0);
        let h = (ah - 2.0 * m).max(180.0);
        let mut rects: Vec<(usize, f32, f32, f32, f32)> = Vec::new();
        let primary = |opens: &[usize]| -> usize {
            opens
                .iter()
                .copied()
                .find(|i| (1..=MAX_TRACE_INSTANCES).contains(i))
                .unwrap_or(opens[0])
        };
        match layout {
            WinLayout::Single => {
                rects.push((primary(&opens), x0, y0, w, h));
            }
            WinLayout::SideBySide | WinLayout::Stacked | WinLayout::Grid => {
                let (cols, rows) = match layout {
                    WinLayout::SideBySide => match n {
                        1 => (1, 1),
                        2 => (2, 1),
                        3 => (3, 1),
                        4 => (2, 2),
                        5 | 6 => (3, 2),
                        7 | 8 => (4, 2),
                        _ => (3, (n + 2) / 3),
                    },
                    WinLayout::Stacked => match n {
                        1 => (1, 1),
                        2 => (1, 2),
                        3 => (1, 3),
                        4 => (2, 2),
                        5 | 6 => (3, 2),
                        7 | 8 => (4, 2),
                        _ => (3, (n + 2) / 3),
                    },
                    _ => match n {
                        1 => (1, 1),
                        2 => (2, 1),
                        3 => (2, 2),
                        4 => (2, 2),
                        5 | 6 => (3, 2),
                        7 | 8 => (4, 2),
                        _ => (3, (n + 2) / 3),
                    },
                };
                let cw = (w - (cols as f32 - 1.0) * g) / cols as f32;
                let ch = (h - (rows as f32 - 1.0) * g) / rows as f32;
                for (j, idx) in opens.iter().enumerate() {
                    let r = j / cols;
                    let c = j % cols;
                    let mut px = x0 + c as f32 * (cw + g);
                    let mut py = y0 + r as f32 * (ch + g);
                    let (mut pw, mut ph) = (cw, ch);
                    if layout == WinLayout::Grid && cols > 1 && r == rows - 1 && n % cols == 1 {
                        px = x0;
                        pw = w;
                    }
                    if py + ph > y0 + h {
                        ph = (y0 + h - py).max(180.0);
                    }
                    rects.push((*idx, px, py, pw.max(300.0), ph.max(180.0)));
                }
            }
            WinLayout::MainLeft => {
                let main = primary(&opens);
                let others: Vec<usize> = opens.iter().copied().filter(|&i| i != main).collect();
                if others.is_empty() {
                    rects.push((main, x0, y0, w, h));
                } else {
                    let right_w = ((w - g) * 0.38).max(300.0);
                    let left_w = (w - g - right_w).max(300.0);
                    let right_w = (w - g - left_w).max(300.0);
                    rects.push((main, x0, y0, left_w, h));
                    let k = others.len();
                    let eh = (h - (k as f32 - 1.0) * g) / k as f32;
                    for (i, idx) in others.iter().enumerate() {
                        let py = y0 + i as f32 * (eh + g);
                        rects.push((*idx, x0 + left_w + g, py, right_w, eh.max(180.0)));
                    }
                }
            }
            WinLayout::MainTop => {
                let main = primary(&opens);
                let others: Vec<usize> = opens.iter().copied().filter(|&i| i != main).collect();
                if others.is_empty() {
                    rects.push((main, x0, y0, w, h));
                } else {
                    let bot_h = ((h - g) * 0.38).max(180.0);
                    let top_h = (h - g - bot_h).max(200.0);
                    let bot_h = (h - g - top_h).max(180.0);
                    rects.push((main, x0, y0, w, top_h));
                    let k = others.len();
                    let ew = (w - (k as f32 - 1.0) * g) / k as f32;
                    for (i, idx) in others.iter().enumerate() {
                        let px = x0 + i as f32 * (ew + g);
                        rects.push((*idx, px, y0 + top_h + g, ew.max(300.0), bot_h));
                    }
                }
            }
            WinLayout::Cascade => {
                // 主窗口放最后、偏移最大，层叠时位于最上层
                let main = primary(&opens);
                let mut order: Vec<usize> =
                    opens.iter().copied().filter(|&i| i != main).collect();
                order.push(main);
                for (j, idx) in order.iter().enumerate() {
                    let off = j as f32 * 28.0;
                    let cw = (aw - off - 24.0).clamp(320.0, (aw * 0.62).max(420.0));
                    let ch = (ah - off - 24.0).max(240.0);
                    rects.push((*idx, 12.0 + off, 12.0 + off, cw, ch));
                }
            }
        }
        let raise_kind = primary(&opens);
        for (idx, px, py, pw, ph) in rects {
            if let Some(win) = self
                .desktops
                .get_mut(cur)
                .and_then(|d| d.wins.get_mut(idx))
            {
                win.pos = [px.max(0.0), py.max(0.0)];
                win.size = [pw.max(300.0), ph.max(180.0)];
            }
            self.mdi_force.insert((cur, idx));
        }
        self.pending_raise = Some((cur, raise_kind, 3));
        self.layout_of.insert(cur, layout);
        self.layout_area.insert(cur, (aw, ah));
        if announce {
            self.status = format!("已应用布局：{}", layout.label());
        }
        if persist {
            self.save_settings();
        }
    }

    fn layout_menu_body(&mut self, ui: &mut egui::Ui) {
        let desk = self.active_desktop;
        self.layout_menu_body_for(ui, desk);
    }

    fn layout_menu_body_for(&mut self, ui: &mut egui::Ui, desk: usize) {
        ui.set_min_width(232.0);
        let mut pick: Option<WinLayout> = None;
        for row in 0..3 {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for col in 0..2 {
                    let l = WinLayout::CARDS[row * 2 + col];
                    if layout_card(ui, l)
                        .on_hover_text(l.hint())
                        .clicked()
                    {
                        pick = Some(l);
                    }
                }
            });
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("层叠").clicked() {
                ui.close();
                self.apply_desktop_layout_for(desk, WinLayout::Cascade, true, true);
            }
            if ui.button("重置默认布局").clicked() {
                ui.close();
                self.reset_desktop_layout_at(desk);
            }
        });
        if let Some(l) = pick {
            ui.close();
            self.apply_desktop_layout_for(desk, l, true, true);
        }
    }

    fn reset_desktop_layout(&mut self) {
        self.reset_desktop_layout_at(self.active_desktop);
    }

    fn reset_desktop_layout_at(&mut self, cur: usize) {
        self.layout_of.remove(&cur);
        self.layout_area.remove(&cur);
        let was_open: Vec<bool> = self
            .desktops
            .get(cur)
            .map(|d| d.wins.iter().map(|w| w.open).collect())
            .unwrap_or_default();
        let mut def = default_desktop(cur);
        if cur > 0 {
            for (i, w) in def.wins.iter_mut().enumerate() {
                w.open = was_open.get(i).copied().unwrap_or(false);
            }
        }
        if let Some(d) = self.desktops.get_mut(cur) {
            let (det, dpos, dsz) = (d.detached, d.detached_pos, d.detached_size);
            *d = def;
            d.detached = det;
            d.detached_pos = dpos;
            d.detached_size = dsz;
        }
        for kind in WIN_KINDS {
            let open = self
                .desktops
                .get(cur)
                .and_then(|d| d.wins.get(kind.idx()))
                .map(|w| w.open)
                .unwrap_or(false);
            if open {
                self.mdi_force.insert((cur, kind.idx()));
            }
        }
        self.save_settings();
    }

    fn time_text(&self, ts: f64, t0: f64, base_unix: Option<f64>) -> String {
        match self.time_format {
            TimeFormat::Relative => format!("{:.6}", ts - t0),
            TimeFormat::Absolute => match base_unix {
                Some(base) if base.abs() > 1.0e8 => format_unix_abs(base + ts),
                _ => format!("{:.6}", ts - t0),
            },
        }
    }

    fn channel_name(&self, frame: &Frame) -> String {
        channel_name_of(&self.project.buses, frame)
    }

    fn col_title(&self, col: TraceCol) -> &'static str {
        if col == TraceCol::Time {
            match self.time_format {
                TimeFormat::Relative => "时间(s)",
                TimeFormat::Absolute => "时间",
            }
        } else {
            col.title()
        }
    }

    pub fn debug_set_filter(&mut self, spec: &str) {
        for part in spec.split('|') {
            let (k, v) = part.split_once('=').unwrap_or(("text", part));
            match k.trim().to_lowercase().as_str() {
                "text" => {
                    self.filter_text = v.to_string();
                    self.filter_text_edit = self.filter_text.clone();
                }
                "kind" => {
                    let key = v.trim().to_lowercase();
                    let vals: Vec<String> = match key.as_str() {
                        "can" => vec!["CAN".into()],
                        "canfd" => vec!["CAN FD".into(), "CAN FD BRS".into()],
                        "eth" => vec!["ETH".into()],
                        "error" | "err" => vec!["ERR".into()],
                        _ => Vec::new(),
                    };
                    if vals.is_empty() {
                        self.filter_sel.remove(&TraceCol::Kind);
                    } else {
                        self.filter_sel.insert(TraceCol::Kind, vals.into_iter().collect());
                    }
                }
                "dir" => {
                    let key = v.trim().to_lowercase();
                    let val = match key.as_str() {
                        "rx" => Some("Rx"),
                        "tx" => Some("Tx"),
                        "none" => Some("—"),
                        _ => None,
                    };
                    match val {
                        Some(w) => {
                            let mut set = HashSet::new();
                            set.insert(w.to_string());
                            self.filter_sel.insert(TraceCol::Dir, set);
                        }
                        None => {
                            self.filter_sel.remove(&TraceCol::Dir);
                        }
                    }
                }
                "ch" => {
                    let set: HashSet<String> = v
                        .split(',')
                        .filter_map(|t| t.trim().parse::<u8>().ok())
                        .map(|c| c.to_string())
                        .collect();
                    if set.is_empty() {
                        self.filter_sel.remove(&TraceCol::Channel);
                    } else {
                        self.filter_sel.insert(TraceCol::Channel, set);
                    }
                }
                "info" => self.filter_info = v.to_string(),
                "q" => {
                    if let Some((ck, val)) = v.split_once(':') {
                        if let Some(c) = TRACE_COLS.iter().copied().find(|c| c.key() == ck.trim())
                        {
                            self.filter_col_q.insert(c, val.trim().to_string());
                        }
                    }
                }
                "popup" => {
                    for c in TRACE_COLS {
                        if c.key() == v.trim() {
                            self.open_trace_filter_popup(c, egui::pos2(520.0, 260.0));
                        }
                    }
                }
                "id" => self.filter_id = v.to_string(),
                "name" => self.filter_name = v.to_string(),
                "len" => self.filter_len = v.to_string(),
                "data" => self.filter_data = v.to_string(),
                "time" => self.filter_time = v.to_string(),
                "sel" => {
                    if let Some((ck, val)) = v.split_once(':') {
                        if let Some(c) = TRACE_COLS.iter().copied().find(|c| c.key() == ck.trim())
                        {
                            self.filter_sel
                                .entry(c)
                                .or_default()
                                .insert(val.trim().to_string());
                        }
                    }
                }
                other => {
                    if let Some(c) = TRACE_COLS.iter().copied().find(|c| c.key() == other) {
                        self.filter_col_q.insert(c, v.to_string());
                    }
                }
            }
        }
        self.filter_dirty = true;
    }

    pub fn debug_add_trace_instances(&mut self, n: usize) {
        let target = n.min(MAX_TRACE_INSTANCES);
        let desk = self.active_desktop;
        for _ in 1..target {
            self.add_trace_instance(desk);
        }
    }

    pub fn debug_add_graphics_instances(&mut self, n: usize) {
        let target = n.min(MAX_GRAPHICS_INSTANCES);
        let desk = self.active_desktop;
        for _ in 1..target {
            self.add_graphics_instance(desk);
        }
    }

    pub fn debug_set_trace_filter_at(&mut self, slot: usize, spec: &str) {
        if slot == 0 {
            self.debug_set_filter(spec);
            return;
        }
        if slot >= MAX_TRACE_INSTANCES || self.extra_traces[slot].is_none() {
            let frames = self.log.as_ref().map(|l| l.frames.len()).unwrap_or(0);
            self.extra_traces[slot] = Some(TraceState::fresh(frames));
        }
        let saved = self.take_trace_work();
        let st = self.extra_traces[slot].take().unwrap_or_default();
        self.put_trace_work(st);
        self.debug_set_filter(spec);
        self.extra_traces[slot] = Some(self.take_trace_work());
        self.put_trace_work(saved);
    }

    pub fn debug_select_signal_at(&mut self, slot: usize, needle: &str) {
        if slot == 0 {
            self.debug_select_signal(needle);
            return;
        }
        if slot >= MAX_GRAPHICS_INSTANCES || self.extra_graphics[slot].is_none() {
            self.extra_graphics[slot] = Some(GraphicsState::default());
        }
        let saved = self.take_graphics_work();
        let st = self.extra_graphics[slot].take().unwrap_or_default();
        self.put_graphics_work(st);
        self.debug_select_signal(needle);
        self.extra_graphics[slot] = Some(self.take_graphics_work());
        self.put_graphics_work(saved);
        self.series_dirty = true;
    }

    pub fn debug_open_dialog(&mut self, spec: &str) {
        match spec.trim().to_lowercase().as_str() {
            "converter" => self.open_converter_dialog(),
            "sources" => self.show_log_sources = true,
            "addbus" => {
                self.add_bus_error.clear();
                self.show_add_bus = true;
            }
            "cantp" => self.open_cantp_dialog(),
            "about" => self.show_about = true,
            _ => {}
        }
    }

    fn ensure_cantp(&mut self) {
        if !self.cantp_dirty {
            return;
        }
        self.cantp_dirty = false;
        self.cantp_analysis = match &self.log {
            Some(log) if !self.project.can_tp.is_empty() => {
                cantp::analyze(&log.frames, &self.project.can_tp)
            }
            _ => TpAnalysis::default(),
        };
        self.col_value_cache.remove(&TraceCol::Tp);
    }

    fn tp_label(&self, frame_idx: usize) -> String {
        self.cantp_analysis
            .frames
            .get(&frame_idx)
            .map(|f| f.cell_label())
            .unwrap_or_else(|| "—".into())
    }

    fn open_cantp_dialog(&mut self) {
        self.cantp_edit = if self.project.can_tp.is_empty() {
            let ch = self
                .project
                .buses
                .iter()
                .find(|b| b.kind != BusKind::Eth)
                .map(|b| b.channel)
                .unwrap_or(1);
            vec![CanTpDraft::blank("CAN-TP 1".into(), ch)]
        } else {
            self.project
                .can_tp
                .iter()
                .map(CanTpDraft::from_config)
                .collect()
        };
        self.cantp_dialog_error.clear();
        self.show_cantp_dialog = true;
    }

    fn commit_cantp_configs(&mut self) -> Result<(), String> {
        let parsed = validate_cantp_drafts(&self.cantp_edit)?;
        let old = std::mem::replace(&mut self.project.can_tp, parsed);
        let count = self.project.can_tp.len();
        if let Some(path) = self.project_path.clone() {
            if let Err(e) = self.project.save(&path) {
                self.project.can_tp = old;
                return Err(e);
            }
            self.status = format!(
                "CAN-TP 配置已保存到工程：{}（{} 条配置）",
                path.display(),
                count
            );
        } else {
            self.status = format!(
                "CAN-TP 配置已更新（{} 条，保存工程后写入 .clp）",
                count
            );
        }
        self.cantp_dirty = true;
        self.col_value_cache.clear();
        self.filter_dirty = true;
        self.view_dirty = true;
        self.mark_all_traces_dirty();
        self.trace_col_popup = None;
        Ok(())
    }

    fn cantp_detail(&self, ui: &mut egui::Ui, frame_idx: usize) {
        let Some(ft) = self.cantp_analysis.frames.get(&frame_idx) else {
            return;
        };
        let cfg = self.project.can_tp.get(ft.cfg_idx);
        let cfg_name = cfg
            .map(|c| c.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| format!("CAN-TP {}", ft.cfg_idx + 1));
        let bad = ft.orphan || matches!(ft.kind, TpKind::Invalid(_));
        let t0 = self.log.as_ref().map(|l| l.t0).unwrap_or(0.0);
        ui.add_space(2.0);
        egui::Frame::new()
            .fill(card_bg())
            .stroke(Stroke::new(1.0, if bad { err_red().gamma_multiply(0.6) } else { border() }))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("CAN-TP")
                            .strong()
                            .size(12.0)
                            .color(accent()),
                    );
                    ui.label(
                        RichText::new(format!("{} · {}", cfg_name, ft.cell_label()))
                            .strong()
                            .size(12.5)
                            .color(if bad { err_red() } else { fg() }),
                    );
                    ui.label(
                        RichText::new(ft.kind.detail())
                            .color(weak())
                            .size(12.0),
                    );
                });
                if let Some(c) = cfg {
                    if let Some(g) = c.groups.get(ft.group_idx) {
                        let func = g
                            .func_id
                            .map(|f| format!("，功能 {:X}", f))
                            .unwrap_or_default();
                        ui.label(
                            RichText::new(format!(
                                "CH{} · {} · 第 {} 组：请求 {} / 响应 {}{}",
                                c.channel,
                                if c.extended {
                                    "29 位扩展帧"
                                } else {
                                    "11 位标准帧"
                                },
                                ft.group_idx + 1,
                                fmt_can_id(g.req_id, c.extended),
                                fmt_can_id(g.resp_id, c.extended),
                                func
                            ))
                            .color(weak())
                            .size(11.5),
                        );
                    }
                }
                if let Some(note) = &ft.note {
                    ui.label(
                        RichText::new(format!("提示：{note}"))
                            .color(if bad { err_red() } else { warn() })
                            .size(11.5),
                    );
                }
                if let Some(mi) = ft.message_idx {
                    if let Some(m) = self.cantp_analysis.messages.get(mi) {
                        let st_color = match m.status {
                            TpStatus::Complete => ok_green(),
                            TpStatus::Incomplete => warn(),
                            TpStatus::Failed => err_red(),
                        };
                        let frame_pos = m
                            .frames
                            .iter()
                            .position(|&fi| fi == frame_idx)
                            .map(|p| p + 1)
                            .unwrap_or(0);
                        let pos_txt = if frame_pos > 0 {
                            format!("第 {}/{} 载荷帧", frame_pos, m.frames.len())
                        } else {
                            format!("流控帧（传输共 {} 载荷帧）", m.frames.len())
                        };
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!("传输 #{}", mi + 1))
                                    .color(accent())
                                    .monospace()
                                    .size(11.5),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{} · ID {}",
                                    if m.functional {
                                        "功能请求"
                                    } else {
                                        m.dir.label()
                                    },
                                    fmt_can_id(m.source_id, m.extended)
                                ))
                                .size(11.5),
                            );
                            ui.label(RichText::new(pos_txt).color(weak()).size(11.5));
                            ui.label(
                                RichText::new(format!("状态 {}", m.status.label()))
                                    .color(st_color)
                                    .strong()
                                    .size(11.5),
                            );
                            ui.label(
                                RichText::new(if m.multi_frame {
                                    format!("多帧 {} 字节", m.declared_len)
                                } else {
                                    "单帧".into()
                                })
                                .color(weak())
                                .size(11.5),
                            );
                        });
                        if !m.fcs.is_empty() {
                            let fcs = m
                                .fcs
                                .iter()
                                .map(|f| {
                                    format!(
                                        "{} (ID {} @{:.6}s)",
                                        f.short(),
                                        fmt_can_id(f.from_id, m.extended),
                                        f.ts - t0
                                    )
                                })
                                .collect::<Vec<_>>()
                                .join("；");
                            ui.label(
                                RichText::new(format!("流控：{fcs}"))
                                    .color(weak())
                                    .size(11.5),
                            );
                        }
                        if let Some(err) = &m.error {
                            ui.label(RichText::new(err).color(err_red()).size(11.5));
                        }
                        let payload_txt = if m.payload.is_empty() {
                            "完整报文（0 字节）：—".to_string()
                        } else {
                            format!(
                                "完整报文（{} 字节）：{}",
                                m.payload.len(),
                                payload_hex(&m.payload)
                            )
                        };
                        ui.add(
                            egui::Label::new(
                                RichText::new(payload_txt).monospace().size(11.5),
                            )
                            .wrap(),
                        );
                    }
                }
            });
    }

    pub fn debug_close_desktop(&mut self, idx: usize) {
        self.close_desktop(idx);
    }

    pub fn debug_select_signal(&mut self, needle: &str) {
        if self.catalog.is_empty() {
            self.rebuild_catalog();
        }
        for part in needle.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if let Some(info) = self.catalog.iter().find(|i| {
                i.key.sig_name.contains(part)
                    || format!("{}::{}", i.key.msg_name, i.key.sig_name).contains(part)
            }) {
                let key = info.key.clone();
                let unit = info.unit.clone();
                if !self.selected_signals.contains(&key) {
                    self.selected_signals.push(key.clone());
                }
                self.graph_units.entry(key).or_insert(unit);
                self.series_dirty = true;
            }
        }
    }

    pub fn debug_graph_opts(&mut self, spec: &str) {
        for part in spec.split(',') {
            let p = part.trim();
            match p {
                "sep" => self.graph_y_separate = true,
                "shared" => self.graph_y_separate = false,
                "xglobal" => {
                    self.graph_x_per_subplot = false;
                    self.graph_zoom = None;
                    self.graph_sig_zoom.clear();
                }
                "xindep" | "xsep" => {
                    self.graph_x_per_subplot = true;
                    self.graph_zoom = None;
                    self.graph_sig_zoom.clear();
                }
                "values" => self.graph_show_values = true,
                "add" => self.graph_add_dialog = true,
                "square" => {
                    for k in &self.selected_signals {
                        self.graph_samples.insert(k.clone(), SampleStyle::Square);
                    }
                }
                "circle" => {
                    for k in &self.selected_signals {
                        self.graph_samples.insert(k.clone(), SampleStyle::Circle);
                    }
                }
                "hex" => self.graph_cols.hex = true,
                "bin" => self.graph_cols.bin = true,
                "dy" => self.graph_cols.dy = true,
                "nomin" => self.graph_cols.min = false,
                "nomax" => self.graph_cols.max = false,
                "diff" => {
                    self.graph_diff = true;
                    if self.graph_cursor_a.is_none() {
                        self.graph_cursor_a = Some(10.0);
                    }
                    if self.graph_cursor_b.is_none() {
                        self.graph_cursor_b = Some(11.0);
                    }
                    self.graph_active_cursor = 1;
                }
                _ => {
                    if let Some(v) = p.strip_prefix("find=") {
                        self.catalog_filter = v.trim().to_string();
                        self.catalog_dirty = true;
                        self.graph_add_dialog = true;
                    } else if let Some(v) = p.strip_prefix("hide=") {
                        let v = v.trim();
                        if let Some(k) = self
                            .selected_signals
                            .iter()
                            .find(|k| k.sig_name.contains(v))
                            .cloned()
                        {
                            self.graph_hidden.insert(k);
                        }
                    } else if let Some(v) = p.strip_prefix("savecfg=") {
                        let name = v.trim().to_string();
                        let cfg = GraphConfig {
                            name: name.clone(),
                            signals: self.selected_signals.clone(),
                            x_signal: self.graph_x_signal.clone(),
                            samples: self.current_graph_samples(),
                        };
                        self.graph_configs.retain(|c| c.name != name);
                        self.graph_configs.push(cfg);
                        self.graph_config_name = name;
                        self.persist_graph_configs_change();
                    } else if let Some(v) = p.strip_prefix("config=") {
                        let want = v.trim().to_lowercase();
                        if let Some(cfg) = self
                            .graph_configs
                            .iter()
                            .find(|c| c.name.to_lowercase() == want)
                            .cloned()
                        {
                            self.apply_graph_config(&cfg);
                        }
                    } else if let Some(v) = p.strip_prefix("yzoom=") {
                        if let Ok(x) = v.parse::<f64>() {
                            self.graph_y_scale = x.clamp(0.25, 200.0);
                        }
                    } else if let Some(v) = p.strip_prefix("ypan=") {
                        if let Ok(x) = v.parse::<f64>() {
                            self.graph_y_pan = x;
                        }
                    } else if let Some(v) = p.strip_prefix("xy=") {
                        if self.catalog.is_empty() {
                            self.rebuild_catalog();
                        }
                        if let Some(info) = self.catalog.iter().find(|i| {
                            i.key.sig_name.contains(v)
                                || format!("{}::{}", i.key.msg_name, i.key.sig_name)
                                    .contains(v)
                        }) {
                            let key = info.key.clone();
                            let unit = info.unit.clone();
                            if !self.selected_signals.contains(&key) {
                                self.selected_signals.push(key.clone());
                            }
                            self.graph_units.entry(key.clone()).or_insert(unit);
                            self.graph_x_signal = Some(key);
                            self.series_dirty = true;
                        }
                    } else if let Some(v) = p.strip_prefix("za=") {
                        if let Ok(x) = v.parse::<f64>() {
                            self.graph_cursor_a = Some(x);
                            self.graph_active_cursor = 1;
                        }
                    } else if let Some(v) = p.strip_prefix("zb=") {
                        if let Ok(x) = v.parse::<f64>() {
                            self.graph_cursor_b = Some(x);
                            self.graph_active_cursor = 2;
                        }
                    } else if let Some(v) = p.strip_prefix("zoom=") {
                        if let Some((a, b)) = v.split_once(':') {
                            if let (Ok(a), Ok(b)) = (a.parse::<f64>(), b.parse::<f64>()) {
                                self.graph_zoom = Some((a, b));
                            }
                        }
                    } else if let Some(v) = p.strip_prefix("axis=") {
                        if let Ok(x) = v.parse::<f32>() {
                            self.graph_axis_font = x.clamp(8.0, 24.0);
                        }
                    } else if let Some(v) = p.strip_prefix("legend=") {
                        if let Ok(x) = v.parse::<f32>() {
                            self.graph_legend_font = x.clamp(8.0, 24.0);
                        }
                    } else if p == "grid=off" || p == "grid=0" {
                        self.graph_show_grid = false;
                    } else if p == "grid=on" || p == "grid=1" {
                        self.graph_show_grid = true;
                    } else if p == "dlg" {
                        self.open_graph_settings_dialog();
                    } else if let Some(v) = p.strip_prefix("xdec=") {
                        let s = v.trim().to_lowercase();
                        self.graph_axis_x.decimals = if s.is_empty() || s == "auto" || s == "-1" {
                            None
                        } else if let Ok(d) = s.parse::<u8>() {
                            Some(d.min(6))
                        } else {
                            None
                        };
                    } else if let Some(v) = p.strip_prefix("xmin=") {
                        self.graph_axis_x.min = v.parse::<f64>().ok();
                    } else if let Some(v) = p.strip_prefix("xmax=") {
                        self.graph_axis_x.max = v.parse::<f64>().ok();
                    } else if let Some(v) = p.strip_prefix("xmajor=") {
                        self.graph_axis_x.major = v.parse::<f64>().ok();
                    } else if let Some(v) = p.strip_prefix("xminor=") {
                        self.graph_axis_x.minor = v.parse::<f64>().ok();
                    } else if let Some(v) = p.strip_prefix("ymin=") {
                        self.graph_axis_y.min = v.parse::<f64>().ok();
                    } else if let Some(v) = p.strip_prefix("ymax=") {
                        self.graph_axis_y.max = v.parse::<f64>().ok();
                    } else if let Some(v) = p.strip_prefix("ymajor=") {
                        self.graph_axis_y.major = v.parse::<f64>().ok();
                    } else if let Some(v) = p.strip_prefix("yminor=") {
                        self.graph_axis_y.minor = v.parse::<f64>().ok();
                    } else if let Some(v) = p.strip_prefix("ydec=") {
                        let s = v.trim().to_lowercase();
                        self.graph_axis_y.decimals = if s.is_empty() || s == "auto" || s == "-1" {
                            None
                        } else if let Ok(d) = s.parse::<u8>() {
                            Some(d.min(6))
                        } else {
                            None
                        };
                    } else if let Some(v) = p.strip_prefix("linew=") {
                        if let Ok(x) = v.parse::<f32>() {
                            self.graph_line_width = x.clamp(0.5, 6.0);
                        }
                    } else if let Some(v) = p
                        .strip_prefix("csv=")
                        .or_else(|| p.strip_prefix("csvview="))
                    {
                        self.graph_export_range = if p.starts_with("csvview=") { 1 } else { 0 };
                        self.graph_export_path = v.trim().to_string();
                        self.graph_export_sel = self
                            .selected_signals
                            .iter()
                            .filter(|k| {
                                !self.graph_hidden.contains(*k)
                                    && self.graph_x_signal.as_ref() != Some(*k)
                            })
                            .cloned()
                            .collect();
                        if self.series_dirty {
                            self.recompute_series();
                        }
                        if let Err(e) = self.export_graph_csv() {
                            self.status = format!("CSV 导出失败：{e}");
                        }
                    } else if let Some((field, v)) = p.split_once('=') {
                        let sig_axis = field.strip_prefix('s').filter(|f| {
                            matches!(
                                *f,
                                "xmin" | "xmax" | "xmajor" | "xminor" | "xdec"
                                    | "ymin" | "ymax" | "ymajor" | "yminor" | "ydec"
                                    | "zoom" | "yzoom"
                            )
                        });
                        if let Some(f) = sig_axis {
                            if let Some((needle, val)) = v.split_once(':') {
                                let key = self
                                    .selected_signals
                                    .iter()
                                    .find(|k| k.sig_name.contains(needle.trim()))
                                    .cloned();
                                if let Some(key) = key {
                                    let mut pair = self.graph_axis_pair(&key);
                                    if f == "zoom" {
                                        if let Some((a, b)) = val.split_once(':') {
                                            if let (Ok(a), Ok(b)) =
                                                (a.parse::<f64>(), b.parse::<f64>())
                                            {
                                                if let Some(z) = set_x_zoom_result(
                                                    self.graph_sig_x_base(&key),
                                                    a,
                                                    b,
                                                ) {
                                                    self.graph_sig_zoom.insert(key.clone(), z);
                                                }
                                            }
                                        }
                                    } else if f == "yzoom" {
                                        if let Some((a, b)) = val.split_once(':') {
                                            if let (Ok(a), Ok(b)) =
                                                (a.parse::<f64>(), b.parse::<f64>())
                                            {
                                                self.graph_sig_y_scale
                                                    .insert(key.clone(), a.clamp(0.25, 200.0));
                                                self.graph_sig_y_pan.insert(key.clone(), b);
                                            }
                                        }
                                    } else {
                                        let num = val.trim().parse::<f64>().ok();
                                        match f {
                                            "xmin" => pair.x.min = num,
                                            "xmax" => pair.x.max = num,
                                            "xmajor" => pair.x.major = num,
                                            "xminor" => pair.x.minor = num,
                                            "xdec" => {
                                                pair.x.decimals =
                                                    num.map(|d| d.max(0.0).min(6.0) as u8)
                                            }
                                            "ymin" => pair.y.min = num,
                                            "ymax" => pair.y.max = num,
                                            "ymajor" => pair.y.major = num,
                                            "yminor" => pair.y.minor = num,
                                            "ydec" => {
                                                pair.y.decimals =
                                                    num.map(|d| d.max(0.0).min(6.0) as u8)
                                            }
                                            _ => {}
                                        }
                                    }
                                    if f != "zoom" && f != "yzoom" {
                                        if pair == AxisPair::default() {
                                            self.graph_signal_axes.remove(&key);
                                        } else {
                                            self.graph_signal_axes.insert(key, pair);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn debug_select_row(&mut self, row: usize) {
        if self.filter_dirty {
            self.rebuild_filter();
        }
        if let Some(log) = &self.log {
            let idx = if self.filter_all {
                (row < log.frames.len()).then_some(row)
            } else {
                self.filtered.get(row).copied()
            };
            if let Some(idx) = idx {
                self.selected_row = Some(idx);
            }
        }
    }

    pub fn debug_set_mode(&mut self, spec: &str) {
        self.trace_mode = if spec.eq_ignore_ascii_case("fixed") {
            DisplayMode::Fixed
        } else {
            DisplayMode::Sequential
        };
        self.view_dirty = true;
    }

    pub fn debug_set_sort(&mut self, spec: &str) {
        let mut parts = spec.split(',');
        let key = parts.next().unwrap_or("time").trim().to_lowercase();
        if matches!(key.as_str(), "none" | "off" | "default" | "raw") {
            self.trace_sort = None;
            self.view_dirty = true;
            return;
        }
        let desc = parts
            .next()
            .map(|s| s.trim().eq_ignore_ascii_case("desc"))
            .unwrap_or(false);
        let col = TRACE_COLS
            .iter()
            .copied()
            .find(|c| c.key() == key)
            .unwrap_or(TraceCol::Time);
        self.trace_sort = Some((col, !desc));
        self.view_dirty = true;
    }

    pub fn debug_jump(&mut self, spec: &str) {
        self.jump_time = spec.to_string();
        if self.filter_dirty {
            self.rebuild_filter();
        }
        if self.view_dirty {
            self.rebuild_view();
        }
        self.do_jump();
    }

    fn sync_dbs(&mut self) {
        let old = std::mem::take(&mut self.dbs);
        let mut by_path: HashMap<PathBuf, Arc<Database>> = HashMap::new();
        for db in old.into_values() {
            by_path.entry(norm_path(Path::new(&db.path))).or_insert(db);
        }
        self.dbs.clear();
        self.db_errors.clear();
        let base = self
            .project_path
            .clone()
            .unwrap_or_else(|| PathBuf::from("."));
        let mut seen: HashMap<u8, String> = HashMap::new();
        for bus in &self.project.buses {
            if bus.kind == BusKind::Eth {
                continue;
            }
            if let Some(other) = seen.get(&bus.channel) {
                self.db_errors.insert(
                    bus.channel,
                    format!(
                        "通道 {} 被多条总线占用（{} / {}），DBC 未加载",
                        bus.channel, other, bus.name
                    ),
                );
                continue;
            }
            seen.insert(bus.channel, bus.name.clone());
            let Some(dbc_rel) = &bus.dbc else { continue };
            let resolved = self.project.resolve_dbc(&base, dbc_rel);
            let key = norm_path(&resolved);
            if let Some(db) = by_path.get(&key) {
                self.dbs.insert(bus.channel, db.clone());
                continue;
            }
            match Database::load(&resolved) {
                Ok(db) => {
                    let arc = Arc::new(db);
                    by_path.insert(key, arc.clone());
                    self.dbs.insert(bus.channel, arc);
                }
                Err(e) => {
                    self.db_errors.insert(bus.channel, e);
                }
            }
        }
    }

    fn mark_all_traces_dirty(&mut self) {
        self.filter_dirty = true;
        self.filter_text_edit = self.filter_text.clone();
        self.col_value_cache.clear();
        self.trace_col_popup = None;
        for st in self.extra_traces.iter_mut().flatten() {
            st.filter_dirty = true;
            st.filter_text_edit = st.filter_text.clone();
            st.col_value_cache.clear();
            st.trace_col_popup = None;
        }
    }

    fn reload_all_dbs(&mut self) {
        self.dbs.clear();
        self.db_errors.clear();
        self.sync_dbs();
        self.rebuild_catalog();
        self.rebuild_stat_rows();
        self.series_dirty = true;
        self.mark_all_traces_dirty();
    }

    fn rebuild_catalog(&mut self) {
        self.catalog.clear();
        let mut channels: Vec<u8> = self.dbs.keys().copied().collect();
        channels.sort_unstable();
        for ch in channels {
            let db = &self.dbs[&ch];
            let bus_name = self
                .project
                .buses
                .iter()
                .find(|b| b.channel == ch && b.kind != BusKind::Eth)
                .map(|b| b.name.clone())
                .unwrap_or_else(|| format!("CH{ch}"));
            for msg in &db.messages {
                for sig in &msg.signals {
                    self.catalog.push(SignalInfo {
                        key: SignalKey {
                            channel: ch,
                            msg_id: msg.id,
                            extended: msg.extended,
                            msg_name: msg.name.clone(),
                            sig_name: sig.name.clone(),
                        },
                        unit: sig.unit.clone(),
                        bus_name: bus_name.clone(),
                        sig_comment: sig.comment.clone(),
                    });
                }
            }
        }
        self.catalog_dirty = true;
        let exists: HashSet<SignalKey> = self.catalog.iter().map(|s| s.key.clone()).collect();
        self.selected_signals.retain(|k| exists.contains(k));
        for st in self.extra_graphics.iter_mut().flatten() {
            st.selected_signals.retain(|k| exists.contains(k));
            st.catalog_dirty = true;
        }
        self.series_dirty = true;
    }

    fn new_project(&mut self) {
        self.project = Project::default();
        self.project_path = None;
        self.cantp_dirty = true;
        self.show_cantp_dialog = false;
        self.graph_configs = self.legacy_graph_configs.clone();
        self.graph_config_name = self.legacy_graph_config_name.clone().unwrap_or_default();
        if self.graph_configs.iter().all(|c| c.name != self.graph_config_name) {
            self.graph_config_name.clear();
        }
        self.project.graph_configs = self.graph_configs_json();
        self.dbs.clear();
        self.db_errors.clear();
        self.rebuild_catalog();
        self.rebuild_stat_rows();
        self.series.clear();
        self.series_ver = self.series_ver.wrapping_add(1);
        self.series_dirty = true;
        self.mark_all_traces_dirty();
        self.status = "已新建空工程".into();
    }

    fn open_project(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("CANLog 工程", &["clp", "json"])
            .pick_file()
        else {
            return;
        };
        self.open_project_path(path);
    }

    pub fn open_project_path(&mut self, path: PathBuf) {
        match Project::load(&path) {
            Ok(mut p) => {
                let loaded_cfgs: Vec<GraphConfig> = p
                    .graph_configs
                    .iter()
                    .filter_map(|v| serde_json::from_value::<GraphConfig>(v.clone()).ok())
                    .collect();
                let mut imported_legacy = false;
                let mut import_error: Option<String> = None;
                if p.graph_configs.is_empty() && !self.legacy_graph_configs.is_empty() {
                    p.graph_configs = self
                        .legacy_graph_configs
                        .iter()
                        .filter_map(|c| serde_json::to_value(c).ok())
                        .collect();
                    self.graph_configs = self.legacy_graph_configs.clone();
                    self.graph_config_name =
                        self.legacy_graph_config_name.clone().unwrap_or_default();
                    if self.graph_configs.iter().all(|c| c.name != self.graph_config_name) {
                        self.graph_config_name.clear();
                    }
                    imported_legacy = true;
                } else {
                    self.graph_configs = loaded_cfgs;
                    self.graph_config_name.clear();
                    self.legacy_graph_configs.clear();
                    self.legacy_graph_config_name = None;
                }
                self.project = p;
                self.project_path = Some(path.clone());
                self.cantp_dirty = true;
                self.col_value_cache.remove(&TraceCol::Tp);
                if imported_legacy {
                    match self.project.save(&path) {
                        Ok(_) => {
                            self.legacy_graph_configs.clear();
                            self.legacy_graph_config_name = None;
                        }
                        Err(e) => import_error = Some(e),
                    }
                }
                self.reload_all_dbs();
                self.open_window(WinKind::Project);
                if let Some(e) = import_error {
                    self.status = format!("已打开工程，但旧曲线配置写入工程失败：{e}");
                } else if imported_legacy {
                    self.status = format!(
                        "已打开工程：{}（{} 条总线，已导入 {} 个旧曲线配置）",
                        self.project.name,
                        self.project.buses.len(),
                        self.graph_configs.len()
                    );
                } else {
                    self.status = format!(
                        "已打开工程：{}（{} 条总线）",
                        self.project.name,
                        self.project.buses.len()
                    );
                }
                self.save_settings();
            }
            Err(e) => self.status = e,
        }
    }

    fn save_project(&mut self, save_as: bool) {
        let path = if save_as || self.project_path.is_none() {
            let dlg = rfd::FileDialog::new()
                .add_filter("CANLog 工程", &["clp"])
                .set_file_name(format!("{}.clp", self.project.name));
            match dlg.save_file() {
                Some(p) => p,
                None => return,
            }
        } else {
            self.project_path.clone().unwrap()
        };
        for bus in &mut self.project.buses {
            if let Some(dbc) = &bus.dbc {
                let p = PathBuf::from(dbc);
                if p.is_absolute() {
                    bus.dbc = Some(Project::relativize(&path, &p));
                }
            }
        }
        self.project.graph_configs = self.graph_configs_json();
        match self.project.save(&path) {
            Ok(_) => {
                self.project_path = Some(path.clone());
                self.legacy_graph_configs.clear();
                self.legacy_graph_config_name = None;
                self.save_settings();
                self.status = format!("工程已保存：{}", path.display());
            }
            Err(e) => self.status = e,
        }
    }

    fn add_bus(&mut self) -> Result<(), String> {
        let name = self.new_bus_name.trim().to_string();
        if name.is_empty() {
            return Err("请填写通道名称".into());
        }
        if self.project.buses.iter().any(|b| {
            b.channel == self.new_bus_channel
                && (b.kind == BusKind::Eth) == (self.new_bus_kind == BusKind::Eth)
        }) {
            return Err(if self.new_bus_kind == BusKind::Eth {
                format!("ETH 通道 {} 已被占用", self.new_bus_channel)
            } else {
                format!("通道 {} 已被占用", self.new_bus_channel)
            });
        }
        let dbc_rel = self.new_bus_dbc.as_ref().map(|p| match &self.project_path {
            Some(pp) => Project::relativize(pp, p),
            None => p.to_string_lossy().replace('\\', "/"),
        });
        let bus = BusConfig {
            name,
            channel: self.new_bus_channel,
            kind: self.new_bus_kind,
            dbc: dbc_rel,
        };
        self.project.buses.push(bus.clone());
        self.project.buses.sort_by_key(|b| b.channel);
        self.new_bus_name.clear();
        self.new_bus_dbc = None;
        self.sync_dbs();
        self.rebuild_catalog();
        self.rebuild_stat_rows();
        self.series_dirty = true;
        self.mark_all_traces_dirty();
        self.status = format!("已添加通道 {}（CH{}）", bus.name, bus.channel);
        Ok(())
    }

    fn commit_bus_config(&mut self) {
        self.sync_dbs();
        self.rebuild_catalog();
        self.rebuild_stat_rows();
        self.series_dirty = true;
        self.mark_all_traces_dirty();
        self.status = format!(
            "总线配置已更新：{} 条总线，{} 个 DBC 已加载",
            self.project.buses.len(),
            self.dbs.len()
        );
    }

    pub fn debug_move_bus(&mut self, spec: &str) {
        if let Some((name, ch)) = spec.split_once(':') {
            if let Ok(ch) = ch.trim().parse::<u8>() {
                let name = name.trim();
                let mut buses = self.project.buses.clone();
                let mut hit = false;
                for b in &mut buses {
                    if b.name.eq_ignore_ascii_case(name) || b.channel.to_string() == name {
                        b.channel = ch;
                        hit = true;
                    }
                }
                if hit {
                    self.project.buses = buses;
                    self.commit_bus_config();
                }
            }
        }
    }

    fn open_log(&mut self) {
        let Some(paths) = rfd::FileDialog::new()
            .add_filter("日志文件", &["asc", "blf", "csv", "pcap", "pcapng", "cap"])
            .pick_files()
        else {
            return;
        };
        self.open_log_paths(paths);
    }

    fn append_log(&mut self) {
        let Some(paths) = rfd::FileDialog::new()
            .add_filter("日志文件", &["asc", "blf", "csv", "pcap", "pcapng", "cap"])
            .pick_files()
        else {
            return;
        };
        if paths.is_empty() {
            return;
        }
        let mut all: Vec<PathBuf> = self
            .log
            .as_ref()
            .map(|l| l.sources.iter().map(|s| s.path.clone()).collect())
            .unwrap_or_default();
        let existing: HashSet<PathBuf> = all.iter().map(|p| norm_path(p)).collect();
        let mut added = 0usize;
        for p in paths {
            if existing.contains(&norm_path(&p)) {
                continue;
            }
            all.push(p);
            added += 1;
        }
        if added == 0 {
            self.status = "所选日志已全部在日志源列表中".into();
            return;
        }
        self.load_log_source_paths(all);
    }

    pub fn open_log_path(&mut self, path: PathBuf) {
        self.open_log_paths(vec![path]);
    }

    pub fn open_log_paths(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        self.load_log_source_paths(paths);
    }

    fn cancel_load_job(&mut self) {
        if let Some(job) = self.load_job.take() {
            job.cancel.store(true, Ordering::Relaxed);
        }
        self.load_seq = self.load_seq.wrapping_add(1);
    }

    fn start_load_job(&mut self, paths: Vec<PathBuf>) {
        if let Some(old) = self.load_job.take() {
            old.cancel.store(true, Ordering::Relaxed);
        }
        self.load_seq = self.load_seq.wrapping_add(1);
        let seq = self.load_seq;
        let progress = Arc::new(std::sync::Mutex::new(LoadProgress {
            stage: "准备加载".into(),
            file_count: paths.len(),
            ..Default::default()
        }));
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel();
        let progress_w = Arc::clone(&progress);
        let cancel_w = Arc::clone(&cancel);
        let paths_w = paths.clone();
        let dbs = self.dbs.clone();
        let buses = self.project.buses.clone();
        std::thread::spawn(move || {
            let res = build_merged_log_bg(&paths_w, progress_w, cancel_w, dbs, buses);
            let _ = tx.send((seq, res));
        });
        self.load_job = Some(LoadJob {
            seq,
            rx,
            progress,
            cancel,
            started: std::time::Instant::now(),
        });
        self.status = format!("正在加载 {} 个日志源…", paths.len());
    }

    fn poll_load_job(&mut self, ctx: &egui::Context) {
        let mut finished: Option<(u64, Result<LoadedLog, String>, bool)> = None;
        if let Some(job) = &self.load_job {
            match job.rx.try_recv() {
                Ok((seq, res)) => {
                    finished = Some((seq, res, job.cancel.load(Ordering::Relaxed)))
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    finished = Some((job.seq, Err("加载线程异常退出".into()), false));
                }
            }
        }
        if let Some((seq, res, cancel_requested)) = finished {
            if self.load_job.as_ref().map(|j| j.seq) == Some(seq) {
                self.load_job = None;
                let res = if cancel_requested {
                    Err(log::LOAD_CANCELLED.to_string())
                } else {
                    res
                };
                match res {
                    Ok(log) => self.install_log(log),
                    Err(e) if e == log::LOAD_CANCELLED => {
                        self.status = "已取消加载".into();
                    }
                    Err(e) => {
                        self.status = e.clone();
                        self.toast = Some(LoadToast {
                            title: "日志加载失败".into(),
                            lines: vec![e],
                            error: true,
                            show_sources: false,
                            created: std::time::Instant::now(),
                            ttl: 8.0,
                        });
                    }
                }
            }
        }
        if self.load_job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
    }

    fn load_progress_dialog(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.load_job else { return };
        let snap = job
            .progress
            .lock()
            .map(|p| p.clone())
            .unwrap_or_else(|e| e.into_inner().clone());
        let cancelling = job.cancel.load(Ordering::Relaxed);
        let elapsed = job.started.elapsed().as_secs_f32();
        let mut want_cancel = false;
        let p = pal();
        egui::Area::new(egui::Id::new("load_progress_dialog"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(p.card_bg)
                    .stroke(Stroke::new(1.0, with_alpha(accent(), 150)))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(18, 14))
                    .show(ui, |ui| {
                        ui.set_width(440.0);
                        ui.label(
                            RichText::new(if cancelling {
                                "正在取消加载…"
                            } else {
                                "正在加载日志"
                            })
                            .strong()
                            .size(14.5)
                            .color(fg()),
                        );
                        ui.add_space(6.0);
                        let stage = if snap.stage.is_empty() {
                            "准备加载"
                        } else {
                            snap.stage.as_str()
                        };
                        let is_merge = stage.contains("合并");
                        let frac = if is_merge {
                            if snap.frames_total > 0 {
                                (snap.frames_merged as f32 / snap.frames_total as f32)
                                    .clamp(0.0, 1.0)
                            } else {
                                0.0
                            }
                        } else if snap.total_bytes > 0 {
                            (snap.total_bytes_done as f32 / snap.total_bytes as f32)
                                .clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        ui.add(
                            egui::ProgressBar::new(frac)
                                .desired_width(440.0)
                                .show_percentage(),
                        );
                        ui.add_space(4.0);
                        ui.label(RichText::new(stage).color(weak()).size(12.0));
                        if stage == "解析日志" && snap.file_count > 0 {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!(
                                        "文件 {}/{}：{}",
                                        snap.file_index, snap.file_count, snap.file_name
                                    ))
                                    .color(fg())
                                    .size(12.5),
                                )
                                .truncate(),
                            );
                            let done_mb = snap.file_bytes_read as f64 / (1024.0 * 1024.0);
                            let total_mb = snap.file_bytes_done as f64 / (1024.0 * 1024.0);
                            ui.label(
                                RichText::new(format!(
                                    "已解析 {} 帧 · {:.1} / {:.1} MB",
                                    snap.file_frames, done_mb, total_mb
                                ))
                                .color(weak())
                                .size(12.0),
                            );
                        } else if is_merge {
                            ui.label(
                                RichText::new(format!(
                                    "已合并 {}/{} 帧",
                                    snap.frames_merged, snap.frames_total
                                ))
                                .color(weak())
                                .size(12.0),
                            );
                        }
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("已用时 {:.1}s", elapsed))
                                    .color(weak())
                                    .size(11.5),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if flat_btn(
                                    ui,
                                    if cancelling { "取消中…" } else { "取消加载" },
                                    false,
                                )
                                .clicked()
                                    && !cancelling
                                {
                                    want_cancel = true;
                                }
                            });
                        });
                    });
            });
        if want_cancel {
            if let Some(job) = &self.load_job {
                job.cancel.store(true, Ordering::Relaxed);
            }
            self.status = "正在取消加载…".into();
        }
    }

    fn load_log_source_paths(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        const BG_LOAD_BYTES: u64 = 48 * 1024 * 1024;
        let total_bytes: u64 = paths
            .iter()
            .filter_map(|p| std::fs::metadata(p).ok().map(|m| m.len()))
            .sum();
        if total_bytes >= BG_LOAD_BYTES {
            self.start_load_job(paths);
            return;
        }
        self.cancel_load_job();
        match build_merged_log(&paths) {
            Ok(log) => self.install_log(log),
            Err(e) => {
                self.status = e.clone();
                self.toast = Some(LoadToast {
                    title: "日志加载失败".into(),
                    lines: vec![e],
                    error: true,
                    show_sources: false,
                    created: std::time::Instant::now(),
                    ttl: 8.0,
                });
            }
        }
    }

    fn close_log(&mut self) {
        self.cancel_load_job();
        self.log = None;
        self.toast = None;
        self.filter_dirty = true;
        self.filter_text_edit = self.filter_text.clone();
        self.filtered.clear();
        self.filter_all = true;
        self.view_rows.clear();
        self.view_dirty = true;
        self.col_value_cache.clear();
        self.trace_col_popup = None;
        self.selected_row = None;
        self.jump_row = None;
        self.trace_expanded.clear();
        self.trace_expanded_view.clear();
        self.trace_scroll_offset = 0.0;
        self.trace_time_window = None;
        self.trace_window_auto = false;
        self.trace_window_locked = false;
        self.show_time_window_dialog = false;
        self.tw_start_edit.clear();
        self.tw_end_edit.clear();
        self.tw_threshold_edit.clear();
        self.tw_msg.clear();
        for st in self.extra_traces.iter_mut().flatten() {
            st.reset_for_log(0);
        }
        self.series.clear();
        self.series_ver = self.series_ver.wrapping_add(1);
        self.series_range.clear();
        self.series_dirty = false;
        self.show_log_sources = false;
        self.status = "已关闭日志".into();
    }

    fn remove_log_source(&mut self, idx: usize) {
        let Some(log) = &self.log else { return };
        let remaining: Vec<PathBuf> = log
            .sources
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != idx)
            .map(|(_, s)| s.path.clone())
            .collect();
        if remaining.is_empty() {
            self.close_log();
        } else {
            self.load_log_source_paths(remaining);
        }
    }

    fn log_sources_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_log_sources {
            return;
        }
        let mut open = true;
        let mut remove_idx: Option<usize> = None;
        let mut add_clicked = false;
        let mut close_all = false;
        let mut close_clicked = false;
        egui::Window::new("日志源管理")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(660.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                let Some(log) = &self.log else {
                    ui.label(RichText::new("尚未加载日志").color(weak()));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if flat_btn(ui, "打开日志…", true).clicked() {
                            add_clicked = true;
                        }
                        if flat_btn(ui, "关闭", false).clicked() {
                            close_clicked = true;
                        }
                    });
                    return;
                };
                let axis = if log.base_unix.is_some() {
                    "绝对时间（按录制时间合并排序）"
                } else {
                    "相对时间（不含日期，按各自相对时间叠加）"
                };
                ui.label(
                    RichText::new(format!(
                        "{} 个日志源 · {} 帧 · 时间轴：{axis}",
                        log.sources.len(),
                        log.frames.len()
                    ))
                    .strong(),
                );
                if !log.warnings.is_empty() {
                    ui.add_space(4.0);
                    for w in log.warnings.iter().take(6) {
                        ui.label(
                            RichText::new(format!("警告：{w}"))
                                .color(warn())
                                .size(11.5),
                        );
                    }
                    if log.warnings.len() > 6 {
                        ui.label(
                            RichText::new(format!("…… 共 {} 条警告", log.warnings.len()))
                                .color(weak())
                                .size(11.5),
                        );
                    }
                }
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .id_salt("log_sources_scroll")
                    .max_height(330.0)
                    .show(ui, |ui| {
                        for (i, s) in log.sources.iter().enumerate() {
                            let name = s
                                .path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string();
                            egui::Frame::new()
                                .fill(card_bg())
                                .stroke(Stroke::new(1.0, border()))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::same(8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(format!("{}. {name}", i + 1)).strong());
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · {} 帧（CAN {} / ETH {} / 错误 {}）",
                                                s.format,
                                                s.frame_count,
                                                s.total_can,
                                                s.total_eth,
                                                s.total_err
                                            ))
                                            .color(weak())
                                            .size(11.5),
                                        );
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if ui.button("移除").clicked() {
                                                remove_idx = Some(i);
                                            }
                                        });
                                    });
                                    ui.label(
                                        RichText::new(s.path.display().to_string())
                                            .color(weak())
                                            .size(11.5),
                                    );
                                    let time_info = match s.unix_start {
                                        Some(u) => format!(
                                            "绝对起始 {}  ·  合并时间轴 {:.3} ~ {:.3} s",
                                            format_unix_abs(u),
                                            s.start,
                                            s.end
                                        ),
                                        None => format!(
                                            "相对时间 0 ~ {:.3} s（无日期）",
                                            s.end - s.start
                                        ),
                                    };
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(time_info).color(weak()).size(11.5),
                                        );
                                        if !s.warnings.is_empty() {
                                            ui.label(
                                                RichText::new(format!(
                                                    "警告 {} 条：{}",
                                                    s.warnings.len(),
                                                    s.warnings[0]
                                                ))
                                                .color(warn())
                                                .size(11.5),
                                            );
                                        }
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("追加日志…").clicked() {
                        add_clicked = true;
                    }
                    if ui.button("关闭日志").clicked() {
                        close_all = true;
                    }
                    if ui.button("关闭").clicked() {
                        close_clicked = true;
                    }
                    ui.label(
                        RichText::new("移除日志源后按剩余源重新合并；同一通道跨日志使用同一 DBC，不支持按日志区分 DBC")
                            .color(weak())
                            .size(11.0),
                    );
                });
            });
        if !open || close_clicked {
            self.show_log_sources = false;
        }
        if let Some(i) = remove_idx {
            self.remove_log_source(i);
        } else if close_all {
            self.close_log();
        } else if add_clicked {
            if self.log.is_some() {
                self.append_log();
            } else {
                self.open_log();
            }
        }
    }

    fn show_toast(&mut self, ctx: &egui::Context) {
        let Some(toast) = self.toast.clone() else {
            return;
        };
        let elapsed = toast.created.elapsed().as_secs_f32();
        if elapsed >= toast.ttl {
            self.toast = None;
            return;
        }
        let remain = (toast.ttl - elapsed).max(0.05);
        ctx.request_repaint_after(std::time::Duration::from_secs_f32(remain));
        let p = pal();
        let accent_col = if toast.error { p.err_red } else { p.ok_green };
        let mut dismiss = false;
        let mut view_sources = false;
        egui::Area::new(egui::Id::new("load_done_toast"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 56.0])
            .interactable(true)
            .movable(false)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(p.card_bg)
                    .stroke(Stroke::new(1.0, with_alpha(accent_col, 170)))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.set_max_width(560.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            let (icon_rect, _) = ui.allocate_exact_size(
                                egui::vec2(26.0, 26.0),
                                Sense::hover(),
                            );
                            ui.painter().circle_filled(
                                icon_rect.center(),
                                13.0,
                                with_alpha(accent_col, 38),
                            );
                            ui.painter().text(
                                icon_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                if toast.error { "!" } else { "✓" },
                                FontId::proportional(15.0),
                                accent_col,
                            );
                            ui.vertical(|ui| {
                                ui.set_max_width(500.0);
                                ui.label(
                                    RichText::new(&toast.title)
                                        .strong()
                                        .size(14.0)
                                        .color(fg()),
                                );
                                for (i, line) in toast.lines.iter().enumerate() {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(line)
                                                .size(if i == 0 { 12.5 } else { 12.0 })
                                                .color(if i == 0 { fg() } else { weak() }),
                                        )
                                        .wrap(),
                                    );
                                }
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    if toast.show_sources
                                        && flat_btn(ui, "查看日志列表", false).clicked()
                                    {
                                        view_sources = true;
                                        dismiss = true;
                                    }
                                    if flat_btn(ui, "关闭", false).clicked() {
                                        dismiss = true;
                                    }
                                });
                            });
                        });
                    });
            });
        if dismiss {
            self.toast = None;
        }
        if view_sources {
            self.show_log_sources = true;
        }
    }

    fn conv_source_is_eth(&self) -> bool {
        let ext = Path::new(self.conv_input.trim())
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        matches!(ext.as_str(), "pcap" | "pcapng" | "cap")
    }

    fn conv_suggest_target(&mut self) {
        let ext = Path::new(self.conv_input.trim())
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        self.conv_format = match ext.as_str() {
            "asc" => ConvertFormat::Blf,
            "blf" | "csv" => ConvertFormat::Asc,
            _ => ConvertFormat::Asc,
        };
    }

    fn conv_update_output(&mut self) {
        let input = Path::new(self.conv_input.trim());
        if input.as_os_str().is_empty() {
            self.conv_output.clear();
            return;
        }
        let stem = input
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "converted".into());
        let name = format!("{stem}_converted.{}", self.conv_format.ext());
        let path = match input.parent() {
            Some(p) if !p.as_os_str().is_empty() => p.join(name),
            _ => PathBuf::from(name),
        };
        self.conv_output = path.display().to_string();
    }

    fn open_converter_dialog(&mut self) {
        self.show_converter = true;
        self.conv_report = None;
        self.conv_msg.clear();
        if self.conv_input.trim().is_empty() {
            if let Some(log) = &self.log {
                if let Some(s) = log.sources.first() {
                    self.conv_input = s.path.display().to_string();
                    self.conv_suggest_target();
                    self.conv_update_output();
                }
            }
        }
    }

    fn run_conversion(&mut self) {
        let input = PathBuf::from(self.conv_input.trim());
        let output = PathBuf::from(self.conv_output.trim());
        self.conv_report = None;
        if input.as_os_str().is_empty() {
            self.conv_msg = "请选择源文件".into();
            return;
        }
        if self.conv_source_is_eth() {
            self.conv_msg =
                "PCAP/PCAPNG 是以太网抓包，仅支持查看，不支持转换为 ASC/BLF/CSV".into();
            return;
        }
        if output.as_os_str().is_empty() {
            self.conv_msg = "请填写输出文件路径".into();
            return;
        }
        if !input.is_file() {
            self.conv_msg = format!("源文件不存在: {}", input.display());
            return;
        }
        if norm_path(&input) == norm_path(&output) {
            self.conv_msg = "输出文件不能与源文件相同".into();
            return;
        }
        match canlog_core::log::convert::convert_with_inferred_format(
            &input,
            &output,
            Some(self.conv_format),
        ) {
            Ok(rep) => {
                self.conv_msg = rep.summary();
                self.conv_report = Some(rep);
            }
            Err(e) => {
                self.conv_msg = format!("转换失败: {e}");
            }
        }
    }

    fn converter_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_converter {
            return;
        }
        let mut open = true;
        let mut pick_input = false;
        let mut pick_output = false;
        let mut do_convert = false;
        let mut open_output = false;
        let mut source_changed = false;
        let mut fmt_changed = false;
        egui::Window::new("日志转换")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(660.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(
                        "CAN 域日志格式互转：ASC / BLF / CSV 可互相转换，CSV 可用「打开日志」重新载入；以太网抓包 PCAP / PCAPNG 仅支持查看，不参与转换。",
                    )
                    .color(weak())
                    .size(12.0),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label("源文件");
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut self.conv_input)
                            .desired_width(470.0)
                            .hint_text("选择 ASC / BLF / CSV 或 PCAP / PCAPNG"),
                    );
                    if r.changed() {
                        source_changed = true;
                    }
                    if ui.button("浏览…").clicked() {
                        pick_input = true;
                    }
                });
                let is_eth = self.conv_source_is_eth();
                if is_eth {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(
                            "该文件是以太网抓包（PCAP/PCAPNG）：只能读取查看，不支持转换为 ASC / BLF / CSV，也不支持 CAN → PCAP。",
                        )
                        .color(warn()),
                    );
                } else {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("目标格式");
                        let before = self.conv_format;
                        egui::ComboBox::from_id_salt("conv_fmt")
                            .selected_text(self.conv_format.label())
                            .width(110.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.conv_format, ConvertFormat::Asc, "ASC");
                                ui.selectable_value(&mut self.conv_format, ConvertFormat::Blf, "BLF");
                                ui.selectable_value(&mut self.conv_format, ConvertFormat::Csv, "CSV");
                            });
                        if before != self.conv_format {
                            fmt_changed = true;
                        }
                        ui.label(
                            RichText::new("CAN / CAN FD / 错误帧互转，以太网帧会被跳过并计数")
                                .color(weak())
                                .size(11.5),
                        );
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("输出文件");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.conv_output)
                                .desired_width(470.0),
                        );
                        if ui.button("浏览…").clicked() {
                            pick_output = true;
                        }
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if flat_btn(ui, "开始转换", true).clicked() {
                            do_convert = true;
                        }
                        if let Some(rep) = &self.conv_report {
                            if flat_btn(ui, "打开输出文件", false).clicked() {
                                open_output = true;
                            }
                            let _ = rep;
                        }
                    });
                }
                if !self.conv_msg.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&self.conv_msg)
                            .color(if self.conv_report.is_some() {
                                ok_green()
                            } else {
                                warn()
                            })
                            .size(12.0),
                    );
                }
                if let Some(rep) = &self.conv_report {
                    ui.label(
                        RichText::new(format!(
                            "输入：{}  ·  输出：{}",
                            rep.input.display(),
                            rep.output.display()
                        ))
                        .color(weak())
                        .size(11.5),
                    );
                    for w in rep.warnings.iter().take(8) {
                        ui.label(
                            RichText::new(format!("警告：{w}"))
                                .color(warn())
                                .size(11.5),
                        );
                    }
                    if rep.warnings.len() > 8 {
                        ui.label(
                            RichText::new(format!("…… 共 {} 条警告", rep.warnings.len()))
                                .color(weak())
                                .size(11.5),
                        );
                    }
                }
            });
        if !open {
            self.show_converter = false;
        }
        if source_changed {
            self.conv_report = None;
            self.conv_msg.clear();
            self.conv_suggest_target();
            self.conv_update_output();
        }
        if fmt_changed {
            self.conv_report = None;
            self.conv_msg.clear();
            if !self.conv_input.trim().is_empty() {
                self.conv_update_output();
            }
        }
        if pick_input {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("日志文件", &["asc", "blf", "csv", "pcap", "pcapng", "cap"])
                .pick_file()
            {
                self.conv_input = p.display().to_string();
                self.conv_report = None;
                self.conv_msg.clear();
                self.conv_suggest_target();
                self.conv_update_output();
            }
        }
        if pick_output {
            let default_name = Path::new(self.conv_output.trim())
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| format!("converted.{}", self.conv_format.ext()));
            if let Some(p) = rfd::FileDialog::new()
                .set_file_name(&default_name)
                .add_filter(self.conv_format.label(), &[self.conv_format.ext()])
                .save_file()
            {
                self.conv_output = p.display().to_string();
                self.conv_report = None;
                self.conv_msg.clear();
            }
        }
        if do_convert {
            self.run_conversion();
        }
        if open_output {
            if let Some(rep) = self.conv_report.clone() {
                self.show_converter = false;
                self.open_log_paths(vec![rep.output]);
            }
        }
    }

    fn about_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_about {
            return;
        }
        let mut open = true;
        let mut close_clicked = false;
        let mut copy_url = false;
        let mut open_url = false;
        egui::Window::new("关于 CANLog Studio")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(540.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    paint_brand_sized(ui, 44.0);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("CANLog Studio")
                                .size(21.0)
                                .strong()
                                .color(fg()),
                        );
                        ui.label(
                            RichText::new(format!(
                                "版本 {APP_VERSION} · CAN / CAN FD / CAN-TP / 以太网 日志分析"
                            ))
                            .color(weak())
                            .size(11.5),
                        );
                    });
                });
                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(card_bg())
                    .stroke(Stroke::new(1.0, border()))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(14, 12))
                    .show(ui, |ui| {
                        ui.set_min_width(480.0);
                        egui::Grid::new("about_info_grid")
                            .num_columns(2)
                            .spacing([18.0, 10.0])
                            .show(ui, |ui| {
                                ui.label(RichText::new("作者").color(weak()).size(12.0));
                                ui.label(
                                    RichText::new(APP_AUTHOR)
                                        .color(fg())
                                        .size(12.5)
                                        .strong(),
                                );
                                ui.end_row();

                                ui.label(RichText::new("许可证").color(weak()).size(12.0));
                                ui.label(RichText::new(APP_LICENSE).color(fg()).size(12.5));
                                ui.end_row();

                                ui.label(RichText::new("GitHub").color(weak()).size(12.0));
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let link = ui
                                        .add(
                                            egui::Link::new(
                                                RichText::new(APP_REPO_URL)
                                                    .size(12.5)
                                                    .color(accent()),
                                            ),
                                        )
                                        .on_hover_text("点击在浏览器中打开");
                                    if link.clicked() {
                                        open_url = true;
                                    }
                                    if mini_btn(ui, "复制地址", accent()).clicked() {
                                        copy_url = true;
                                    }
                                });
                                ui.end_row();
                            });
                    });
                ui.add_space(8.0);
                ui.label(
                    RichText::new("本工具完全本地离线运行，不联网、不采集数据。")
                        .color(weak())
                        .size(11.0),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if flat_btn(ui, "关闭", true).clicked() {
                            close_clicked = true;
                        }
                    });
                });
            });
        if copy_url {
            ctx.copy_text(APP_REPO_URL.to_string());
            self.status = format!("已复制 GitHub 地址：{APP_REPO_URL}");
            self.toast = Some(LoadToast {
                title: "已复制 GitHub 地址".into(),
                lines: vec![APP_REPO_URL.to_string()],
                error: false,
                show_sources: false,
                created: std::time::Instant::now(),
                ttl: 2.5,
            });
        }
        if open_url {
            match open_external_url(APP_REPO_URL) {
                Ok(()) => self.status = format!("已在浏览器中打开 {APP_REPO_URL}"),
                Err(e) => self.status = format!("无法打开浏览器：{e}"),
            }
        }
        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if !open || close_clicked || esc {
            self.show_about = false;
        }
    }

    fn install_log(&mut self, log: LoadedLog) {
        let name = log.display_name();
        let n = log.frames.len();
        let total_can = log.total_can;
        let total_eth = log.total_eth;
        let total_err = log.total_err;
        let source_count = log.sources.len();
        let w = log.warnings.len();
        let stats_ready = log.stats_ready;
        self.log = Some(log);
        self.cantp_dirty = true;
        self.filter_dirty = true;
        self.filter_text_edit = self.filter_text.clone();
        self.col_value_cache.clear();
        self.trace_col_popup = None;
        self.selected_row = None;
        self.jump_row = None;
        self.filtered.clear();
        self.filter_all = true;
        self.view_rows.clear();
        self.view_dirty = true;
        self.trace_expanded.clear();
        self.trace_expanded_view.clear();
        self.trace_scroll_offset = 0.0;
        self.trace_time_window = None;
        self.trace_window_auto = false;
        self.trace_window_locked = false;
        self.show_time_window_dialog = false;
        self.tw_start_edit.clear();
        self.tw_end_edit.clear();
        self.tw_threshold_edit.clear();
        self.tw_msg.clear();
        self.show_preset_save = false;
        for st in self.extra_traces.iter_mut().flatten() {
            st.reset_for_log(n);
        }
        self.catalog_dirty = true;
        for st in self.extra_graphics.iter_mut().flatten() {
            st.catalog_dirty = true;
            st.catalog_visible.clear();
            st.graph_zoom = None;
            st.graph_sig_zoom.clear();
            st.graph_sig_y_scale.clear();
            st.graph_sig_y_pan.clear();
            st.graph_drag_signal = None;
            st.graph_cursor_a = None;
            st.graph_cursor_b = None;
            st.graph_active_cursor = 1;
            st.graph_hover_x = None;
        }
        self.graph_clear_views();
        self.graph_cursor_a = None;
        self.graph_cursor_b = None;
        self.graph_active_cursor = 1;
        self.graph_hover_x = None;
        self.series.clear();
        self.series_ver = self.series_ver.wrapping_add(1);
        self.series_range.clear();
        self.series_dirty = true;
        self.open_window(WinKind::Trace(0));
        if !stats_ready {
            self.rebuild_stat_rows();
        }
        let mut toast_lines = vec![
            name.clone(),
            format!(
                "{} 个日志源 · {} 帧（CAN {} / ETH {} / 错误 {}）",
                source_count, n, total_can, total_eth, total_err
            ),
        ];
        if w > 0 {
            toast_lines.push(format!("{} 条警告，可在「日志源管理」中查看详情", w));
        }
        self.toast = Some(LoadToast {
            title: "日志加载完成".into(),
            lines: toast_lines,
            error: false,
            show_sources: source_count > 1,
            created: std::time::Instant::now(),
            ttl: if w > 0 { 8.0 } else { 6.0 },
        });
        self.status = format!(
            "已加载 {}：{} 个日志源，{} 帧（CAN {}，ETH {}，错误 {}）{}",
            name,
            source_count,
            n,
            total_can,
            total_eth,
            total_err,
            if w > 0 {
                format!("，{} 条警告", w)
            } else {
                String::new()
            }
        );
    }

    fn ensure_col_candidates(&mut self, col: TraceCol) {
        if self.col_value_cache.contains_key(&col) {
            return;
        }
        const CAP: usize = 500;
        let mut out: Vec<ColCand> = Vec::new();
        if let Some(log) = &self.log {
            match col {
                TraceCol::Channel => {
                    let mut chs: Vec<u8> = self.project.buses.iter().map(|b| b.channel).collect();
                    chs.extend(log.channel_counts.keys().copied());
                    chs.sort_unstable();
                    chs.dedup();
                    for ch in chs {
                        let label = channel_search_text(&self.project.buses, ch);
                        let count = log.channel_counts.get(&ch).copied().unwrap_or(0);
                        out.push(ColCand {
                            value: ch.to_string(),
                            label,
                            count,
                        });
                    }
                }
                TraceCol::ChannelName => {
                    let mut map: HashMap<String, usize> = HashMap::new();
                    for frame in &log.frames {
                        let n = channel_name_of(&self.project.buses, frame);
                        *map.entry(n).or_insert(0) += 1;
                    }
                    out = cands_from_map(map, false);
                }
                TraceCol::Dir => {
                    let mut rx = 0usize;
                    let mut tx = 0usize;
                    let mut none = 0usize;
                    for frame in &log.frames {
                        match frame_dir_text(frame) {
                            "Rx" => rx += 1,
                            "Tx" => tx += 1,
                            _ => none += 1,
                        }
                    }
                    if rx > 0 {
                        out.push(ColCand {
                            value: "Rx".into(),
                            label: "Rx".into(),
                            count: rx,
                        });
                    }
                    if tx > 0 {
                        out.push(ColCand {
                            value: "Tx".into(),
                            label: "Tx".into(),
                            count: tx,
                        });
                    }
                    if none > 0 {
                        out.push(ColCand {
                            value: "—".into(),
                            label: "—（无方向）".into(),
                            count: none,
                        });
                    }
                }
                TraceCol::Kind => {
                    const KINDS: [&str; 5] = ["CAN", "CAN FD", "CAN FD BRS", "ETH", "ERR"];
                    let mut counts = [0usize; 5];
                    for frame in &log.frames {
                        let k = frame_kind_text(frame);
                        if let Some(i) = KINDS.iter().position(|x| *x == k) {
                            counts[i] += 1;
                        }
                    }
                    for (i, k) in KINDS.iter().enumerate() {
                        if counts[i] > 0 {
                            out.push(ColCand {
                                value: (*k).into(),
                                label: (*k).into(),
                                count: counts[i],
                            });
                        }
                    }
                }
                TraceCol::Id => {
                    let mut map: HashMap<String, usize> = HashMap::new();
                    for r in &log.stat_rows {
                        if r.id_label != "ETH" {
                            *map.entry(r.id_label.clone()).or_insert(0) += r.count;
                        }
                    }
                    out = cands_from_map(map, false);
                }
                TraceCol::Name => {
                    let mut map: HashMap<String, usize> = HashMap::new();
                    for r in &log.stat_rows {
                        if r.id_label != "ETH" {
                            *map.entry(r.msg_name.clone()).or_insert(0) += r.count;
                        }
                    }
                    for frame in &log.frames {
                        match frame {
                            Frame::Eth(e) => {
                                let info = log::pcap::parse_eth(&e.bytes);
                                let n = if info.app_name.is_empty() {
                                    "—".to_string()
                                } else {
                                    info.app_name.clone()
                                };
                                *map.entry(n).or_insert(0) += 1;
                            }
                            Frame::Error(e) => {
                                *map.entry(e.text.clone()).or_insert(0) += 1;
                            }
                            _ => {}
                        }
                    }
                    out = cands_from_map(map, false);
                }
                TraceCol::Len => {
                    let mut map: HashMap<String, usize> = HashMap::new();
                    for frame in &log.frames {
                        let len = match frame {
                            Frame::Can(f) => Some(f.data.len()),
                            Frame::Eth(e) => Some(e.bytes.len()),
                            Frame::Error(_) => None,
                        };
                        if let Some(l) = len {
                            *map.entry(l.to_string()).or_insert(0) += 1;
                        }
                    }
                    out = cands_from_map(map, true);
                }
                TraceCol::Data => {
                    let mut map: HashMap<String, usize> = HashMap::new();
                    for frame in &log.frames {
                        let s = match frame {
                            Frame::Can(f) => Some(can_data_text(&f.data)),
                            Frame::Eth(e) => Some(hex_preview(&e.bytes, 24)),
                            Frame::Error(_) => None,
                        };
                        if let Some(s) = s {
                            if s.is_empty() {
                                continue;
                            }
                            if !map.contains_key(&s) && map.len() >= CAP {
                                break;
                            }
                            *map.entry(s).or_insert(0) += 1;
                        }
                    }
                    out = cands_from_map(map, false);
                }
                TraceCol::Tp => {
                    let mut map: HashMap<String, usize> = HashMap::new();
                    for i in 0..log.frames.len() {
                        let s = self.tp_label(i);
                        *map.entry(s).or_insert(0) += 1;
                    }
                    out = cands_from_map(map, false);
                }
                TraceCol::Info => {
                    let mut map: HashMap<String, usize> = HashMap::new();
                    let dbs = &self.dbs;
                    for frame in &log.frames {
                        let s = frame_info_text(dbs, frame);
                        if s.is_empty() {
                            continue;
                        }
                        if !map.contains_key(&s) && map.len() >= CAP {
                            break;
                        }
                        *map.entry(s).or_insert(0) += 1;
                    }
                    out = cands_from_map(map, false);
                }
                c if c.is_eth_only() => {
                    let mut map: HashMap<String, usize> = HashMap::new();
                    for frame in &log.frames {
                        if let Frame::Eth(e) = frame {
                            let info = log::pcap::parse_eth(&e.bytes);
                            if let Some(v) = eth_filter_value(&info, c) {
                                if !map.contains_key(&v) && map.len() >= CAP {
                                    break;
                                }
                                *map.entry(v).or_insert(0) += 1;
                            }
                        }
                    }
                    out = cands_from_map(map, false);
                }
                _ => {}
            }
        }
        self.col_value_cache.insert(col, out);
    }

    fn rebuild_stat_rows(&mut self) {
        self.col_value_cache.clear();
        let Some(log) = &mut self.log else { return };
        compute_stat_rows(log, &self.dbs, &self.project.buses, None);
    }

    fn rebuild_filter(&mut self) {
        if self.cantp_dirty {
            self.ensure_cantp();
        }
        self.filter_dirty = false;
        self.view_dirty = true;
        let terms: Vec<String> = self
            .filter_text
            .split_whitespace()
            .map(|s| s.to_lowercase())
            .collect();
        let id_terms: Vec<String> = self
            .filter_id
            .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
            .filter_map(|t| {
                let t = t.trim().trim_start_matches("0x").trim_start_matches("0X");
                if t.is_empty() {
                    None
                } else {
                    Some(t.to_ascii_lowercase())
                }
            })
            .collect();
        let name_f = self.filter_name.trim().to_lowercase();
        let data_f: String = self
            .filter_data
            .chars()
            .filter(|c| c.is_ascii_hexdigit())
            .collect::<String>()
            .to_lowercase();
        let len_spec = parse_num_range(&self.filter_len, false);
        let time_spec = parse_num_range(&self.filter_time, true);
        let info_f = self.filter_info.trim().to_lowercase();
        let selected: HashMap<TraceCol, HashSet<String>> = self
            .filter_sel
            .iter()
            .filter(|(_, s)| !s.is_empty())
            .map(|(k, v)| (*k, v.clone()))
            .collect();
        let col_q: Vec<(TraceCol, String)> = self
            .filter_col_q
            .iter()
            .filter_map(|(k, v)| {
                let t = v.trim().to_string();
                if t.is_empty() {
                    None
                } else {
                    Some((*k, t.to_ascii_lowercase()))
                }
            })
            .collect();
        let active = !terms.is_empty()
            || !id_terms.is_empty()
            || !name_f.is_empty()
            || !data_f.is_empty()
            || len_spec.is_some()
            || time_spec.is_some()
            || !info_f.is_empty()
            || !selected.is_empty()
            || !col_q.is_empty();
        let need_eth_parse = selected
            .keys()
            .any(|c| c.is_eth_only() || *c == TraceCol::Name || *c == TraceCol::Info)
            || col_q
                .iter()
                .any(|(c, _)| c.is_eth_only() || *c == TraceCol::Name || *c == TraceCol::Info);
        let buses = self.project.buses.clone();
        let Some(log) = &self.log else { return };
        if !active {
            self.filtered.clear();
            self.filter_all = true;
            return;
        }
        let t0 = log.t0;
        let dbs = &self.dbs;
        let mut out = Vec::new();
        for (i, frame) in log.frames.iter().enumerate() {
            if let Some(spec) = len_spec {
                if !selected.contains_key(&TraceCol::Len) {
                    let flen = match frame {
                        Frame::Can(f) => Some(f.data.len() as f64),
                        Frame::Eth(e) => Some(e.bytes.len() as f64),
                        Frame::Error(_) => None,
                    };
                    if !flen.map(|v| spec.matches(v)).unwrap_or(false) {
                        continue;
                    }
                }
            }
            if let Some(spec) = time_spec {
                if !spec.matches(frame.ts() - t0) {
                    continue;
                }
            }
            if !id_terms.is_empty() && !selected.contains_key(&TraceCol::Id) {
                let ok = match frame {
                    Frame::Can(f) => id_terms
                        .iter()
                        .any(|t| hex_id_contains(f.id, f.extended, t)),
                    _ => false,
                };
                if !ok {
                    continue;
                }
            }
            if !name_f.is_empty() && !selected.contains_key(&TraceCol::Name) {
                let ok = match frame {
                    Frame::Can(f) => dbs
                        .get(&f.channel)
                        .and_then(|db| db.message(f.id, f.extended))
                        .map(|m| m.name.to_lowercase().contains(&name_f))
                        .unwrap_or(false),
                    Frame::Eth(e) => {
                        contains_ignore_case(&log::pcap::describe_eth(&e.bytes), &name_f)
                    }
                    Frame::Error(e) => contains_ignore_case(&e.text, &name_f),
                };
                if !ok {
                    continue;
                }
            }
            if !data_f.is_empty() && !selected.contains_key(&TraceCol::Data) {
                let ok = match frame {
                    Frame::Can(f) => hex_contains(&f.data, &data_f),
                    Frame::Eth(e) => hex_contains(&e.bytes, &data_f),
                    Frame::Error(_) => false,
                };
                if !ok {
                    continue;
                }
            }
            let info_pending = !info_f.is_empty() && !selected.contains_key(&TraceCol::Info);
            if !selected.is_empty() || !col_q.is_empty() || info_pending {
                let eth_parsed = if need_eth_parse {
                    match frame {
                        Frame::Eth(e) => Some(log::pcap::parse_eth(&e.bytes)),
                        _ => None,
                    }
                } else {
                    None
                };
                let mut info_computed = false;
                let mut info_txt = String::new();
                let ensure_info = |buf: &mut String, done: &mut bool| {
                    if *done {
                        return;
                    }
                    *done = true;
                    match frame {
                        Frame::Can(f) => *buf = can_info_text(dbs, f),
                        Frame::Eth(_) => {
                            if let Some(inf) = eth_parsed.as_ref() {
                                *buf = inf.summary.clone();
                            }
                        }
                        Frame::Error(_) => {}
                    }
                };
                if info_pending {
                    ensure_info(&mut info_txt, &mut info_computed);
                    if !contains_ignore_case(&info_txt, &info_f) {
                        continue;
                    }
                }
                if !selected.is_empty() {
                    let mut ok = true;
                    for (col, set) in &selected {
                        let hit = match col {
                            TraceCol::Channel => set.contains(&frame.channel().to_string()),
                            TraceCol::ChannelName => set.contains(&channel_name_of(&buses, frame)),
                            TraceCol::Dir => set.contains(frame_dir_text(frame)),
                            TraceCol::Kind => set.contains(frame_kind_text(frame)),
                            TraceCol::Id => matches!(
                                frame,
                                Frame::Can(f)
                                    if set.contains(&can_id_label(f.id, f.extended))
                            ),
                            TraceCol::Name => match frame {
                                Frame::Can(f) => {
                                    let nm = dbs
                                        .get(&f.channel)
                                        .and_then(|db| db.message(f.id, f.extended))
                                        .map(|m| m.name.as_str())
                                        .unwrap_or("(未定义)");
                                    set.contains(nm)
                                }
                                Frame::Eth(_) => eth_parsed
                                    .as_ref()
                                    .map(|info| {
                                        let nm = if info.app_name.is_empty() {
                                            "—"
                                        } else {
                                            info.app_name.as_str()
                                        };
                                        set.contains(nm)
                                    })
                                    .unwrap_or(false),
                                Frame::Error(e) => set.contains(&e.text),
                            },
                            TraceCol::Len => match frame {
                                Frame::Can(f) => set.contains(&f.data.len().to_string()),
                                Frame::Eth(e) => set.contains(&e.bytes.len().to_string()),
                                Frame::Error(_) => false,
                            },
                            TraceCol::Data => match frame {
                                Frame::Can(f) => set.contains(&can_data_text(&f.data)),
                                Frame::Eth(e) => set.contains(&hex_preview(&e.bytes, 24)),
                                Frame::Error(_) => false,
                            },
                            TraceCol::Tp => {
                                matches!(frame, Frame::Can(_))
                                    && set.contains(&self.tp_label(i))
                            }
                            TraceCol::Info => {
                                ensure_info(&mut info_txt, &mut info_computed);
                                set.contains(&info_txt)
                            }
                            c if c.is_eth_only() => eth_parsed
                                .as_ref()
                                .and_then(|info| eth_filter_value(info, *c))
                                .map(|v| set.contains(&v))
                                .unwrap_or(false),
                            _ => true,
                        };
                        if !hit {
                            ok = false;
                            break;
                        }
                    }
                    if !ok {
                        continue;
                    }
                }
                if !col_q.is_empty() {
                    let mut ok = true;
                    for (col, q) in &col_q {
                        if selected.contains_key(col) {
                            continue;
                        }
                        let hit = match col {
                            TraceCol::Channel => contains_ignore_case(
                                &channel_search_text(&buses, frame.channel()),
                                q,
                            ),
                            TraceCol::ChannelName => {
                                contains_ignore_case(&channel_name_of(&buses, frame), q)
                            }
                            TraceCol::Dir => contains_ignore_case(frame_dir_label(frame), q),
                            TraceCol::Kind => contains_ignore_case(frame_kind_text(frame), q),
                            TraceCol::Tp => {
                                matches!(frame, Frame::Can(_))
                                    && contains_ignore_case(&self.tp_label(i), q)
                            }
                            TraceCol::Info => {
                                ensure_info(&mut info_txt, &mut info_computed);
                                contains_ignore_case(&info_txt, q)
                            }
                            c if c.is_eth_only() => eth_parsed
                                .as_ref()
                                .and_then(|info| eth_filter_value(info, *c))
                                .map(|v| contains_ignore_case(&v, q))
                                .unwrap_or(false),
                            _ => true,
                        };
                        if !hit {
                            ok = false;
                            break;
                        }
                    }
                    if !ok {
                        continue;
                    }
                }
            }
            if terms.is_empty() {
                out.push(i);
                continue;
            }
            let hay = frame_haystack(frame, dbs);
            if terms.iter().all(|t| hay.contains(t.as_str())) {
                out.push(i);
            }
        }
        self.filtered = out;
        self.filter_all = false;
    }

    fn rebuild_view(&mut self) {
        if self.cantp_dirty {
            self.ensure_cantp();
        }
        self.view_dirty = false;
        let mode = self.trace_mode;
        let sort = self.trace_sort;
        let Some(log) = &self.log else {
            self.view_rows.clear();
            return;
        };
        let frames = &log.frames;
        let t0 = log.t0;

        let old_window = self.trace_time_window;
        if !self.trace_window_locked {
            let cand_len = if self.filter_all {
                frames.len()
            } else {
                self.filtered.len()
            };
            let limit = self.trace_auto_window_rows.max(1);
            if cand_len > limit {
                let first_rel = if self.filter_all {
                    frames.first().map(|f| f.ts() - t0).unwrap_or(0.0)
                } else {
                    self.filtered
                        .first()
                        .map(|&i| frames[i].ts() - t0)
                        .unwrap_or(0.0)
                };
                let nth_rel = if self.filter_all {
                    frames[limit - 1].ts() - t0
                } else {
                    frames[self.filtered[limit - 1]].ts() - t0
                };
                self.trace_time_window = Some((first_rel, nth_rel.max(first_rel)));
                self.trace_window_auto = true;
            } else {
                self.trace_time_window = None;
                self.trace_window_auto = false;
            }
        }
        let win = self.trace_time_window;
        if win != old_window {
            self.trace_scroll_offset = 0.0;
        }
        let (lo, hi) = match win {
            Some((a, b)) => {
                let eps = TRACE_WINDOW_EPS;
                if self.filter_all {
                    (
                        frames.partition_point(|f| f.ts() - t0 < a - eps),
                        frames.partition_point(|f| f.ts() - t0 <= b + eps),
                    )
                } else {
                    (
                        self.filtered
                            .partition_point(|&i| frames[i].ts() - t0 < a - eps),
                        self.filtered
                            .partition_point(|&i| frames[i].ts() - t0 <= b + eps),
                    )
                }
            }
            None => (
                0,
                if self.filter_all {
                    frames.len()
                } else {
                    self.filtered.len()
                },
            ),
        };
        let hi = hi.max(lo);
        let mut rows: Vec<usize> = match mode {
            DisplayMode::Sequential => {
                if self.filter_all {
                    (lo..hi).collect()
                } else {
                    self.filtered[lo..hi].to_vec()
                }
            }
            DisplayMode::Fixed => {
                let mut map: HashMap<(u8, u8, u32, bool), usize> = HashMap::new();
                let mut out: Vec<usize> = Vec::new();
                for pos in lo..hi {
                    let fi = if self.filter_all {
                        pos
                    } else {
                        self.filtered[pos]
                    };
                    let key = match &frames[fi] {
                        Frame::Can(c) => (c.channel, 1u8, c.id, c.extended),
                        Frame::Eth(e) => (e.channel, 2u8, 0, false),
                        Frame::Error(e) => (e.channel, 3u8, 0, false),
                    };
                    if let Some(&old_pos) = map.get(&key) {
                        out[old_pos] = fi;
                    } else {
                        map.insert(key, out.len());
                        out.push(fi);
                    }
                }
                out
            }
        };
        let skip_sort = match sort {
            None => true,
            Some((TraceCol::Time, true)) if mode == DisplayMode::Sequential => true,
            _ => false,
        };
        if !skip_sort {
            let (scol, asc) = sort.unwrap();
            match scol {
                TraceCol::Time => rows.sort_by(|&a, &b| {
                    frames[a]
                        .ts()
                        .partial_cmp(&frames[b].ts())
                        .unwrap_or(std::cmp::Ordering::Equal)
                }),
                TraceCol::Channel => rows.sort_by_key(|&i| frames[i].channel()),
                TraceCol::Dir => rows.sort_by_key(|&i| match &frames[i] {
                    Frame::Can(f) => match f.dir_tx {
                        Some(true) => 2u8,
                        Some(false) => 1u8,
                        None => 0u8,
                    },
                    Frame::Eth(e) => match e.dir_tx {
                        Some(true) => 2u8,
                        Some(false) => 1u8,
                        None => 0u8,
                    },
                    Frame::Error(_) => 0u8,
                }),
                TraceCol::Kind => rows.sort_by_key(|&i| match frame_kind_text(&frames[i]) {
                    "CAN" => 1u8,
                    "CAN FD" => 2u8,
                    "CAN FD BRS" => 3u8,
                    "ETH" => 4u8,
                    "ERR" => 5u8,
                    _ => 0u8,
                }),
                TraceCol::Id => rows.sort_by_key(|&i| match &frames[i] {
                    Frame::Can(f) => (0u8, u8::from(f.extended), f.id),
                    _ => (1u8, 0u8, 0u32),
                }),
                TraceCol::Len => rows.sort_by_key(|&i| match &frames[i] {
                    Frame::Can(f) => f.data.len(),
                    Frame::Eth(e) => e.bytes.len(),
                    Frame::Error(_) => 0,
                }),
                TraceCol::Name => {
                    let dbs = &self.dbs;
                    rows.sort_by_cached_key(|&i| match &frames[i] {
                        Frame::Can(c) => dbs
                            .get(&c.channel)
                            .and_then(|db| db.message(c.id, c.extended))
                            .map(|m| m.name.clone())
                            .unwrap_or_else(|| "(未定义)".into()),
                        Frame::Eth(e) => {
                            let n = log::pcap::parse_eth(&e.bytes).app_name;
                            if n.is_empty() {
                                "—".to_string()
                            } else {
                                n
                            }
                        }
                        Frame::Error(e) => e.text.clone(),
                    });
                }
                TraceCol::ChannelName => {
                    rows.sort_by_cached_key(|&i| {
                        let f = &frames[i];
                        (channel_name_of(&self.project.buses, f), f.channel())
                    });
                }
                TraceCol::Vlan => {
                    rows.sort_by_key(|&i| match &frames[i] {
                        Frame::Eth(e) => (
                            1u8,
                            log::pcap::parse_eth(&e.bytes).vlan.unwrap_or(u16::MAX),
                        ),
                        _ => (0u8, 0u16),
                    });
                }
                TraceCol::SrcPort => {
                    rows.sort_by_key(|&i| match &frames[i] {
                        Frame::Eth(e) => (
                            1u8,
                            log::pcap::parse_eth(&e.bytes)
                                .src_port
                                .unwrap_or(u16::MAX),
                        ),
                        _ => (0u8, 0u16),
                    });
                }
                TraceCol::DstPort => {
                    rows.sort_by_key(|&i| match &frames[i] {
                        Frame::Eth(e) => (
                            1u8,
                            log::pcap::parse_eth(&e.bytes)
                                .dst_port
                                .unwrap_or(u16::MAX),
                        ),
                        _ => (0u8, 0u16),
                    });
                }
                TraceCol::SrcMac
                | TraceCol::DstMac
                | TraceCol::EtherType
                | TraceCol::SrcIp
                | TraceCol::DstIp
                | TraceCol::Protocol => {
                    rows.sort_by_cached_key(|&i| match &frames[i] {
                        Frame::Eth(e) => {
                            let inf = log::pcap::parse_eth(&e.bytes);
                            let v = match scol {
                                TraceCol::SrcMac => inf.src_mac,
                                TraceCol::DstMac => inf.dst_mac,
                                TraceCol::EtherType => format!(
                                    "{:04X} {}",
                                    inf.ethertype, inf.ethertype_name
                                ),
                                TraceCol::SrcIp => inf.src_ip,
                                TraceCol::DstIp => inf.dst_ip,
                                TraceCol::Protocol => inf.protocol,
                                _ => String::new(),
                            };
                            (1u8, v)
                        }
                        _ => (0u8, String::new()),
                    });
                }
                TraceCol::Data => {
                    rows.sort_by(|&a, &b| {
                        let ka = match &frames[a] {
                            Frame::Can(f) => (0u8, f.data.as_slice()),
                            Frame::Eth(e) => (1u8, e.bytes.as_slice()),
                            Frame::Error(_) => (2u8, &[] as &[u8]),
                        };
                        let kb = match &frames[b] {
                            Frame::Can(f) => (0u8, f.data.as_slice()),
                            Frame::Eth(e) => (1u8, e.bytes.as_slice()),
                            Frame::Error(_) => (2u8, &[] as &[u8]),
                        };
                        ka.0.cmp(&kb.0).then_with(|| ka.1.cmp(kb.1))
                    });
                }
                TraceCol::Tp => {
                    rows.sort_by_cached_key(|&i| {
                        let s = self.tp_label(i);
                        if !matches!(frames[i], Frame::Can(_)) || s == "—" {
                            (1u8, String::new())
                        } else {
                            (0u8, s)
                        }
                    });
                }
                TraceCol::Info => {
                    let dbs = &self.dbs;
                    rows.sort_by_cached_key(|&i| frame_info_text(dbs, &frames[i]));
                }
            }
            if !asc {
                rows.reverse();
            }
        }
        self.view_rows = rows;
        if let Some(sel) = self.selected_row {
            if !self.view_rows.contains(&sel) {
                self.selected_row = None;
            }
        }
        self.rebuild_expanded_view();
    }

    fn expanded_extra_for_frame(&self, frame_idx: usize) -> f32 {
        let Some(log) = &self.log else {
            return 0.0;
        };
        let Some(f) = log.frames.get(frame_idx) else {
            return 0.0;
        };
        let n = match f {
            Frame::Can(c) => match self.decode_frame(c) {
                Some((_, d)) => d.len().max(1),
                None => 1,
            },
            Frame::Eth(_) => 7,
            Frame::Error(_) => 1,
        };
        let lines = (n.min(60)) as f32;
        let more = if n > 60 { 18.0 } else { 0.0 };
        45.0 + lines * 18.0 + more
    }

    fn rebuild_expanded_view(&mut self) {
        let mut v: Vec<(usize, f32)> = Vec::new();
        if !self.trace_expanded.is_empty() {
            let mut found: Vec<(usize, usize)> = Vec::new();
            for (pos, fi) in self.view_rows.iter().enumerate() {
                if self.trace_expanded.contains(fi) {
                    found.push((pos, *fi));
                }
            }
            for (pos, fi) in found {
                let h = self.expanded_extra_for_frame(fi);
                if h > 0.0 {
                    v.push((pos, h));
                }
            }
        }
        self.trace_expanded_view = v;
    }

    fn expanded_extra_at(&self, pos: usize) -> f32 {
        match self
            .trace_expanded_view
            .binary_search_by_key(&pos, |e| e.0)
        {
            Ok(i) => self.trace_expanded_view[i].1,
            Err(_) => 0.0,
        }
    }

    fn extra_before(&self, pos: usize) -> f64 {
        let idx = self
            .trace_expanded_view
            .partition_point(|e| e.0 < pos);
        self.trace_expanded_view[..idx]
            .iter()
            .map(|e| e.1 as f64)
            .sum()
    }

    fn row_y(&self, pos: usize) -> f64 {
        pos as f64 * TRACE_ROW_H as f64 + self.extra_before(pos)
    }

    fn total_trace_height(&self) -> f64 {
        self.view_rows.len() as f64 * TRACE_ROW_H as f64
            + self.trace_expanded_view.iter().map(|e| e.1 as f64).sum::<f64>()
    }

    fn recompute_series(&mut self) {
        self.series_dirty = false;
        self.series.clear();
        self.series_ver = self.series_ver.wrapping_add(1);
        let Some(log) = &self.log else { return };
        let mut all_keys: Vec<SignalKey> = self.selected_signals.clone();
        for st in self.extra_graphics.iter().flatten() {
            for k in &st.selected_signals {
                if !all_keys.contains(k) {
                    all_keys.push(k.clone());
                }
            }
        }
        struct PlanEntry {
            key_idx: usize,
            sigs: Vec<(usize, Option<u64>)>,
        }
        struct MsgPlan {
            muxor_idx: Option<usize>,
            entries: Vec<PlanEntry>,
        }
        let mut plans: HashMap<(u8, u32, bool), MsgPlan> = HashMap::new();
        for (key_idx, key) in all_keys.iter().enumerate() {
            let Some(db) = self.dbs.get(&key.channel) else { continue };
            let Some(msg) = db.message(key.msg_id, key.extended) else { continue };
            let plan = plans
                .entry((key.channel, key.msg_id, key.extended))
                .or_insert_with(|| {
                    let muxor_idx = msg.signals.iter().position(|sig| {
                        matches!(
                            sig.mux,
                            MuxType::Multiplexor | MuxType::MultiplexedAndMultiplexor(_)
                        )
                    });
                    MsgPlan {
                        muxor_idx,
                        entries: Vec::new(),
                    }
                });
            let sigs: Vec<(usize, Option<u64>)> = msg
                .signals
                .iter()
                .enumerate()
                .filter_map(|(i, sig)| {
                    if sig.name != key.sig_name {
                        return None;
                    }
                    let req = match sig.mux {
                        MuxType::Multiplexed(v) | MuxType::MultiplexedAndMultiplexor(v) => {
                            Some(v)
                        }
                        _ => None,
                    };
                    Some((i, req))
                })
                .collect();
            if !sigs.is_empty() {
                plan.entries.push(PlanEntry { key_idx, sigs });
            }
        }
        let mut cols: Vec<Vec<(f64, f64)>> = vec![Vec::new(); all_keys.len()];
        let mut last_ts: Vec<Option<u64>> = vec![None; all_keys.len()];
        let t0 = log.t0;
        for frame in &log.frames {
            let Frame::Can(f) = frame else { continue };
            let Some(plan) = plans.get(&(f.channel, f.id, f.extended)) else {
                continue;
            };
            let Some(db) = self.dbs.get(&f.channel) else {
                continue;
            };
            let Some(msg) = db.message(f.id, f.extended) else {
                continue;
            };
            let mux_value = plan
                .muxor_idx
                .and_then(|i| extract_raw(&f.data, &msg.signals[i]).map(|r| r as u64));
            let t = f.ts - t0;
            for entry in &plan.entries {
                let mut value = None;
                for &(sig_idx, req) in &entry.sigs {
                    if let Some(v) = req {
                        if mux_value != Some(v) {
                            continue;
                        }
                    }
                    let sig = &msg.signals[sig_idx];
                    if let Some(raw) = extract_raw(&f.data, sig) {
                        value = Some(raw as f64 * sig.factor + sig.offset);
                        break;
                    }
                }
                if let Some(v) = value {
                    let tb = t.to_bits();
                    if last_ts[entry.key_idx] == Some(tb) {
                        continue;
                    }
                    last_ts[entry.key_idx] = Some(tb);
                    cols[entry.key_idx].push((t, v));
                }
            }
        }
        let mut result: HashMap<SignalKey, Vec<(f64, f64)>> = HashMap::new();
        self.series_range.clear();
        for (idx, pts) in cols.into_iter().enumerate() {
            if pts.is_empty() {
                continue;
            }
            let k = &all_keys[idx];
            let mut it = pts.iter().filter(|(_, v)| v.is_finite());
            if let Some((t0, v0)) = it.next() {
                let (mut vmin, mut vmax, mut tmin, mut tmax) = (*v0, *v0, *t0, *t0);
                for (t, v) in it {
                    vmin = vmin.min(*v);
                    vmax = vmax.max(*v);
                    tmin = tmin.min(*t);
                    tmax = tmax.max(*t);
                }
                self.series_range
                    .insert(k.clone(), (vmin, vmax, tmin, tmax));
            }
            result.insert(k.clone(), pts);
        }
        self.series = result;
    }

    fn decode_frame<'a>(&'a self, f: &CanFrame) -> Option<(&'a Message, Vec<DecodedSignal>)> {
        let db = self.dbs.get(&f.channel)?;
        let msg = db.message(f.id, f.extended)?;
        Some((msg, db.decode_signals(msg, &f.data)))
    }

    // ---------- main window ----------

    fn rename_desktop_dialog(&mut self, ctx: &egui::Context) {
        let Some(idx) = self.rename_desktop_idx else {
            return;
        };
        if idx >= self.desktops.len() {
            self.rename_desktop_idx = None;
            return;
        }
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new("重命名桌面")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(RichText::new(format!("桌面 {}", idx + 1)).color(weak()));
                let te = ui.add(
                    egui::TextEdit::singleline(&mut self.rename_desktop_text)
                        .desired_width(240.0),
                );
                if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    confirm = true;
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if flat_btn(ui, "确定", true).clicked() {
                        confirm = true;
                    }
                    if flat_btn(ui, "取消", false).clicked() {
                        cancel = true;
                    }
                });
                ui.label(
                    RichText::new("名称会显示在主窗口页签和独立窗口标题上；桌面上的窗口布局按桌面分别保存")
                        .color(weak())
                        .size(10.5),
                );
            });
        if confirm {
            let name = self.rename_desktop_text.trim().to_string();
            if !name.is_empty() {
                if let Some(d) = self.desktops.get_mut(idx) {
                    d.name = name;
                }
                self.save_settings();
            }
            self.rename_desktop_idx = None;
        } else if cancel || !open {
            self.rename_desktop_idx = None;
        }
    }

    fn main_top(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("main_top")
            .frame(
                egui::Frame::new()
                    .fill(header_bg())
                    .inner_margin(Margin::symmetric(12, 6)),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
                ui.horizontal(|ui| {
                    paint_brand(ui);
                    ui.add_space(1.0);
                    ui.label(
                        RichText::new("CANLog Studio")
                            .size(15.5)
                            .strong()
                            .color(fg()),
                    );
                    ui.add_space(2.0);
                    top_menu(ui, "文件", |ui| {
                        if ui.button("新建工程").clicked() {
                            ui.close();
                            self.new_project();
                        }
                        if ui.button("打开工程…").clicked() {
                            ui.close();
                            self.open_project();
                        }
                        ui.separator();
                        if ui.button("保存工程").clicked() {
                            ui.close();
                            self.save_project(false);
                        }
                        if ui.button("另存为…").clicked() {
                            ui.close();
                            self.save_project(true);
                        }
                        ui.separator();
                        if ui.button("打开日志 (ASC/BLF/CSV/PCAP)…").clicked() {
                            ui.close();
                            self.open_log();
                        }
                        if ui.button("追加日志…").clicked() {
                            ui.close();
                            self.append_log();
                        }
                        if ui
                            .add_enabled(self.log.is_some(), egui::Button::new("日志源管理…"))
                            .clicked()
                        {
                            ui.close();
                            self.show_log_sources = true;
                        }
                        if ui
                            .add_enabled(self.log.is_some(), egui::Button::new("关闭日志"))
                            .clicked()
                        {
                            ui.close();
                            self.close_log();
                        }
                    });
                    top_menu(ui, "窗口", |ui| {
                        let desk = self.active_desktop;
                        let mut prev_group = 0u8;
                        for kind in self.available_kinds() {
                            let group = match kind {
                                WinKind::Project => 0,
                                WinKind::Trace(_) => 1,
                                WinKind::Graphics(_) => 2,
                                WinKind::Stats => 3,
                            };
                            if prev_group != 0 && group != prev_group {
                                ui.separator();
                            }
                            prev_group = group;
                            let mut on = self
                                .desktops
                                .get(desk)
                                .and_then(|d| d.wins.get(kind.idx()))
                                .map(|w| w.open)
                                .unwrap_or(false);
                            if ui.checkbox(&mut on, kind.title()).changed() {
                                self.set_win_open_at(desk, kind, on);
                            }
                        }
                        ui.separator();
                        if ui
                            .add_enabled(
                                self.trace_instance_count() < MAX_TRACE_INSTANCES,
                                egui::Button::new("+ 添加 Trace 窗口"),
                            )
                            .clicked()
                        {
                            ui.close();
                            self.add_trace_instance(desk);
                        }
                        if ui
                            .add_enabled(
                                self.graphics_instance_count() < MAX_GRAPHICS_INSTANCES,
                                egui::Button::new("+ 添加 Graphics 窗口"),
                            )
                            .clicked()
                        {
                            ui.close();
                            self.add_graphics_instance(desk);
                        }
                        ui.separator();
                        if ui.button("层叠").clicked() {
                            ui.close();
                            self.arrange_desktop(false);
                        }
                        if ui.button("平铺").clicked() {
                            ui.close();
                            self.arrange_desktop(true);
                        }
                        if ui.button("重置当前桌面布局").clicked() {
                            ui.close();
                            self.reset_desktop_layout();
                        }
                        ui.separator();
                        if ui.button("关闭当前桌面全部窗口").clicked() {
                            ui.close();
                            let cur = self.active_desktop;
                            if let Some(d) = self.desktops.get_mut(cur) {
                                for w in &mut d.wins {
                                    w.open = false;
                                }
                            }
                            self.save_settings();
                        }
                        if ui
                            .add_enabled(
                                self.desktops.len() > 1,
                                egui::Button::new("关闭当前桌面"),
                            )
                            .on_disabled_hover_text("至少需要保留一个桌面")
                            .clicked()
                        {
                            ui.close();
                            self.close_desktop(self.active_desktop);
                        }
                        ui.separator();
                        if ui
                            .add_enabled(
                                self.desktops.len() < MAX_DESKTOPS,
                                egui::Button::new("新建桌面"),
                            )
                            .clicked()
                        {
                            ui.close();
                            self.add_desktop();
                        }
                    });
                    top_menu(ui, "布局", |ui| self.layout_menu_body(ui));
                    let mut pick_theme: Option<UiTheme> = None;
                    top_menu(ui, "主题", |ui| {
                        if ui
                            .selectable_label(self.ui_theme == UiTheme::Dark, "深色")
                            .clicked()
                        {
                            pick_theme = Some(UiTheme::Dark);
                            ui.close();
                        }
                        if ui
                            .selectable_label(self.ui_theme == UiTheme::Light, "浅色")
                            .clicked()
                        {
                            pick_theme = Some(UiTheme::Light);
                            ui.close();
                        }
                    });
                    if let Some(t) = pick_theme {
                        if t != self.ui_theme {
                            self.apply_theme(ui.ctx(), t);
                        }
                    }
                    top_menu(ui, "工具", |ui| {
                        if ui.button("日志转换…").clicked() {
                            ui.close();
                            self.open_converter_dialog();
                        }
                        if ui.button("DBC Editor").clicked() {
                            ui.close();
                            self.open_dbc_editor(None);
                        }
                    });
                    top_menu(ui, "关于", |ui| {
                        if ui.button("关于 CANLog Studio…").clicked() {
                            ui.close();
                            self.show_about = true;
                        }
                    });
                    vsep(ui, 18.0);
                    if top_icon_button(ui, TopIcon::Project, "打开工程").clicked() {
                        self.open_project();
                    }
                    if top_icon_button(ui, TopIcon::Log, "打开日志").clicked() {
                        self.open_log();
                    }
                    if top_icon_button(ui, TopIcon::Save, "保存").clicked() {
                        self.save_project(false);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let title = match &self.project_path {
                            Some(p) => format!(
                                "{}  ·  {}",
                                self.project.name,
                                p.file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                            ),
                            None => format!("{}（未保存）", self.project.name),
                        };
                        ui.label(RichText::new(title).color(weak()).size(12.5));
                    });
                });
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                    ui.label(RichText::new("桌面").color(pal().hint).size(11.5));
                    ui.add_space(6.0);
                    let n = self.desktops.len();
                    let cur = self.active_desktop;
                    let mut switch: Option<usize> = None;
                    let mut tab_action: Option<(usize, bool)> = None;
                    let mut focus_detached: Option<usize> = None;
                    let mut rename_open: Option<usize> = None;
                    let mut close_desk: Option<usize> = None;
                    for i in 0..n {
                        let name = self.desktops[i].name.clone();
                        let detached = self.desktops[i].detached;
                        let resp = desktop_tab(
                            ui,
                            &name,
                            cur == i,
                            detached,
                            ui.scope_id().with(("desk_tab", i)),
                        )
                        .on_hover_text(if detached {
                            "该桌面在独立窗口打开，点击聚焦；右键可合回主窗口或重命名"
                        } else {
                            "点击切换桌面；右键可在独立窗口打开或重命名；每个桌面可自由摆放 Trace / Graphics 等子窗口"
                        });
                        let clicked = resp.clicked();
                        let _ = resp.context_menu(|ui| {
                            if detached {
                                if ui.button("合回主窗口").clicked() {
                                    tab_action = Some((i, false));
                                    ui.close();
                                }
                            } else if ui.button("在独立窗口打开").clicked() {
                                tab_action = Some((i, true));
                                ui.close();
                            }
                            if ui.button("重命名桌面…").clicked() {
                                rename_open = Some(i);
                                ui.close();
                            }
                            ui.separator();
                            if ui
                                .add_enabled(n > 1, egui::Button::new("关闭桌面"))
                                .on_disabled_hover_text("至少需要保留一个桌面")
                                .clicked()
                            {
                                close_desk = Some(i);
                                ui.close();
                            }
                        });
                        if clicked {
                            if detached {
                                focus_detached = Some(i);
                            } else if cur != i {
                                switch = Some(i);
                            }
                        }
                    }
                    if let Some(i) = close_desk {
                        self.close_desktop(i);
                    }
                    if let Some(i) = rename_open {
                        self.rename_desktop_idx = Some(i);
                        self.rename_desktop_text = self
                            .desktops
                            .get(i)
                            .map(|d| d.name.clone())
                            .unwrap_or_default();
                    }
                    if let Some((i, to_detach)) = tab_action {
                        if to_detach {
                            self.detach_desktop(i);
                        } else {
                            self.dock_desktop(i);
                        }
                    }
                    if let Some(i) = focus_detached {
                        ui.ctx().send_viewport_cmd_to(
                            egui::ViewportId::from_hash_of(("desktop_detach", i)),
                            egui::ViewportCommand::Focus,
                        );
                    }
                    if let Some(i) = switch {
                        self.active_desktop = i;
                        self.save_settings();
                    }
                    let can_new = self.desktops.len() < MAX_DESKTOPS;
                    ui.add_space(4.0);
                    let new_col = if can_new { accent() } else { pal().hint };
                    let new_resp = mini_btn_sized(ui, "+ 新建桌面", new_col, 12.0)
                        .on_hover_text(format!(
                            "新建一个空白桌面（最多 {MAX_DESKTOPS} 个，当前 {} 个）",
                            self.desktops.len()
                        ));
                    if can_new && new_resp.clicked() {
                        self.add_desktop();
                    }
                    vsep(ui, 16.0);
                    let desk = self.active_desktop;
                    let desk_wins = self
                        .desktops
                        .get(desk)
                        .map(|d| d.wins.clone())
                        .unwrap_or_default();
                    {
                        let kind = WinKind::Project;
                        let on = desk_wins
                            .get(kind.idx())
                            .map(|w| w.open)
                            .unwrap_or(false);
                        if win_chip(ui, kind.title(), on)
                            .on_hover_text(if on {
                                "点击关闭该子窗口"
                            } else {
                                "点击打开该子窗口"
                            })
                            .clicked()
                        {
                            self.set_win_open_at(desk, kind, !on);
                        }
                    }
                    let trace_open_count = (0..MAX_TRACE_INSTANCES)
                        .filter(|&s| {
                            self.instance_exists(WinKind::Trace(s as u8))
                                && desk_wins
                                    .get(WinKind::Trace(s as u8).idx())
                                    .map(|w| w.open)
                                    .unwrap_or(false)
                        })
                        .count();
                    let trace_label = if trace_open_count > 0 {
                        format!("Trace ({trace_open_count})")
                    } else {
                        "Trace".to_string()
                    };
                    top_menu_resp(ui, &trace_label, |ui| self.trace_menu_body(ui, desk))
                        .on_hover_text("选择或添加 Trace 后台窗口");
                    let graphics_open_count = (0..MAX_GRAPHICS_INSTANCES)
                        .filter(|&s| {
                            self.instance_exists(WinKind::Graphics(s as u8))
                                && desk_wins
                                    .get(WinKind::Graphics(s as u8).idx())
                                    .map(|w| w.open)
                                    .unwrap_or(false)
                        })
                        .count();
                    let graphics_label = if graphics_open_count > 0 {
                        format!("Graphics ({graphics_open_count})")
                    } else {
                        "Graphics".to_string()
                    };
                    top_menu_resp(ui, &graphics_label, |ui| {
                        self.graphics_menu_body(ui, desk)
                    })
                    .on_hover_text("选择或添加 Graphics 后台窗口");
                    {
                        let kind = WinKind::Stats;
                        let on = desk_wins
                            .get(kind.idx())
                            .map(|w| w.open)
                            .unwrap_or(false);
                        if win_chip(ui, kind.title(), on)
                            .on_hover_text(if on {
                                "点击关闭该子窗口"
                            } else {
                                "点击打开该子窗口"
                            })
                            .clicked()
                        {
                            self.set_win_open_at(desk, kind, !on);
                        }
                    }
                    vsep(ui, 16.0);
                    layout_pill_button(ui, |ui| self.layout_menu_body(ui)).on_hover_text(
                        "快速排列当前桌面的子窗口：左右分屏 / 上下分屏 / 左主右辅 / 上主下辅 / 四宫格 / 单窗铺满",
                    );
                    let log_label = self.log.as_ref().map(|log| {
                        let first = log.first_source_name();
                        let short = short_log_name(&first, 24);
                        let multi = log.sources.len() > 1;
                        let text = if multi {
                            format!(
                                "日志: {} 等 {} 个 · 点击可查看更多",
                                short,
                                log.sources.len()
                            )
                        } else {
                            format!("日志: {} · {} 帧", short, log.frames.len())
                        };
                        let hover = format!(
                            "当前日志：{}（点击查看日志源列表）",
                            log.display_name()
                        );
                        (text, hover)
                    });
                    if let Some((text, hover)) = log_label {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let resp = ghost_btn_colored(ui, &text, weak()).on_hover_text(hover);
                            if resp.clicked() {
                                self.toast = None;
                                self.show_log_sources = true;
                            }
                        });
                    }
                });
            });
    }

    fn main_status(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("main_status")
            .frame(
                egui::Frame::new()
                    .fill(header_bg())
                    .inner_margin(Margin::symmetric(12, 4)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.status).color(weak()));
                    if let Some(log) = &self.log {
                        if !log.warnings.is_empty() {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "警告 {} 条：{}",
                                        log.warnings.len(),
                                        log.warnings[0]
                                    ))
                                    .color(warn()),
                                );
                            });
                        }
                    }
                });
            });
    }

    fn main_home(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(bg())
                    .inner_margin(Margin::same(18)),
            )
            .show(ui, |ui| {
                ui.label(RichText::new("工作区").size(20.0).strong());
                ui.add_space(2.0);
                ui.label(
                    RichText::new(
                        "用顶部菜单或下方按钮打开工程与日志。顶部「桌面」栏可像 CANoe 一样切换多个桌面（默认 6 个，可继续新建），工程配置 / Trace / Graphics / Statistics 作为子窗口在当前桌面内自由拖动、缩放和关闭；每个桌面的窗口布局会记住，「布局」菜单或「桌面」栏的「布局」按钮可一键分屏排列。",
                    )
                    .color(weak()),
                );
                ui.add_space(14.0);
                let total_w = ui.available_width();
                let card_w = ((total_w - 12.0) / 2.0).max(280.0);
                let dbc_count = self.project.buses.iter().filter(|b| b.dbc.is_some()).count();
                let log_info: Option<(String, String, String, String)> =
                    self.log.as_ref().map(|log| {
                        let src_info = if log.sources.len() > 1 {
                            format!("{} 个日志源（按绝对时间合并）", log.sources.len())
                        } else {
                            log.path.display().to_string()
                        };
                        (
                            log.display_name(),
                            log.format.to_string(),
                            format!(
                                "{} 帧（CAN {} · ETH {} · 错误 {}）",
                                log.frames.len(),
                                log.total_can,
                                log.total_eth,
                                log.total_err
                            ),
                            format!("时长 {:.3} s  ·  {}", log.t_end - log.t0, src_info),
                        )
                    });
                ui.horizontal_top(|ui| {
                    egui::Frame::new()
                        .fill(card_bg())
                        .stroke(Stroke::new(1.0, border()))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::same(14))
                        .show(ui, |ui| {
                            ui.set_width(card_w);
                            ui.set_min_height(176.0);
                            ui.label(RichText::new("工程").size(15.0).strong());
                            ui.add_space(4.0);
                            ui.label(RichText::new(&self.project.name).strong());
                            ui.label(
                                RichText::new(match &self.project_path {
                                    Some(p) => p.display().to_string(),
                                    None => "尚未保存到文件".into(),
                                })
                                .color(weak())
                                .size(12.0),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(format!(
                                    "{} 条总线 · {} 个 DBC · {} 个 DBC 已加载",
                                    self.project.buses.len(),
                                    dbc_count,
                                    self.dbs.len()
                                ))
                                .color(weak())
                                .size(12.0),
                            );
                            if !self.db_errors.is_empty() {
                                ui.label(
                                    RichText::new(format!("{} 个 DBC 加载失败", self.db_errors.len()))
                                        .color(err_red())
                                        .size(12.0),
                                );
                            }
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                if flat_btn(ui, "打开工程…", true).clicked() {
                                    self.open_project();
                                }
                                if flat_btn(ui, "工程配置窗口", false).clicked() {
                                    self.open_window(WinKind::Project);
                                }
                            });
                        });
                    egui::Frame::new()
                        .fill(card_bg())
                        .stroke(Stroke::new(1.0, border()))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::same(14))
                        .show(ui, |ui| {
                            ui.set_width(card_w);
                            ui.set_min_height(176.0);
                            ui.label(RichText::new("日志").size(15.0).strong());
                            ui.add_space(4.0);
                            match &log_info {
                                Some((name, format, counts, dur)) => {
                                    ui.label(RichText::new(name).strong());
                                    ui.label(
                                        RichText::new(format!("格式 {format}  ·  {counts}"))
                                            .color(weak())
                                            .size(12.0),
                                    );
                                    ui.label(RichText::new(dur).color(weak()).size(12.0));
                                }
                                None => {
                                    ui.label(RichText::new("尚未加载日志").color(weak()));
                                    ui.label(
                                        RichText::new("支持 ASC / BLF / CSV / PCAP / PCAPNG，可一次选择多个日志按时间合并")
                                            .color(weak())
                                            .size(12.0),
                                    );
                                }
                            }
                            ui.add_space(10.0);
                            ui.horizontal_wrapped(|ui| {
                                if flat_btn(ui, "打开日志…", true).clicked() {
                                    self.open_log();
                                }
                                if self.log.is_some() && flat_btn(ui, "追加日志…", false).clicked() {
                                    self.append_log();
                                }
                                if self.log.is_some() && flat_btn(ui, "日志源管理…", false).clicked() {
                                    self.show_log_sources = true;
                                }
                                if flat_btn(ui, "Trace", false).clicked() {
                                    self.open_window(WinKind::Trace(0));
                                }
                                if flat_btn(ui, "Graphics", false).clicked() {
                                    self.open_window(WinKind::Graphics(0));
                                }
                                if flat_btn(ui, "Statistics", false).clicked() {
                                    self.open_window(WinKind::Stats);
                                }
                            });
                        });
                });
                ui.add_space(16.0);
                ui.label(RichText::new("使用提示").strong());
                for line in [
                    "· 多桌面：顶部切换桌面，右键桌面页签可重命名、分离或关闭（至少保留一个）；窗口可自由拖动/缩放/关闭；「窗口」菜单支持层叠、平铺、重置布局；「布局」菜单可按图示一键分屏（左右/上下/左主右辅/上主下辅/四宫格/单窗铺满）。",
                    "· 多 Trace / Graphics：点击顶部「Trace」或「Graphics」可接入已有后台窗口（1~4 个）或添加新后台窗口；同一后台可同时接入多个桌面/分离窗口，内容完全同步镜像；每个后台拥有独立的筛选、列、排序与曲线信号。",
                    "· 多日志合并：打开日志可多选，或用「追加日志…」/「日志源管理…」管理日志源；含绝对时间的日志按录制时间合并且按时间排序，同一通道在不同日志中对应不同 DBC 的场景不做区分，建议同一工程内同通道使用同一 DBC。",
                    "· Trace 窗口：点每行前的 + 展开信号解析；「列配置」提供 CAN / CAN FD / ETH 预设并可保存自定义列；时间格式可切换相对秒或年月日时分秒.毫秒。",
                    "· 工程配置窗口：每条总线的名称、日志通道号、类型、DBC 均可直接修改，改通道后立即重新绑定 DBC 并刷新解码、曲线与统计。",
                    "· Graphics 窗口：点击右上角图例可隐藏曲线；左侧 Y 轴滚轮缩放、拖动平移（图内 Ctrl+滚轮也可缩放 Y）；「配置」可保存/加载信号组合；左侧显示当前值/最小/最大。",
                    "· Statistics 窗口：按 CH / ID 统计帧数、速率与平均长度。",
                    "· 工具 → 日志转换：支持 CAN 域 ASC / BLF / CSV 互相转换（CSV 可重新打开）；PCAP / PCAPNG 为以太网抓包，仅支持查看，不参与转换。",
                ] {
                    ui.label(RichText::new(line).color(weak()).size(12.0));
                }
            });
    }

    // ---------- project config window ----------

    fn project_window(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(panel_bg())
                    .inner_margin(Margin::same(12)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("project_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("工程信息").size(14.0).strong().color(weak()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ghost_btn(ui, "另存为…").clicked() {
                            self.save_project(true);
                        }
                        if ghost_btn(ui, "保存").clicked() {
                            self.save_project(false);
                        }
                        if ghost_btn(ui, "打开…").clicked() {
                            self.open_project();
                        }
                        if ghost_btn(ui, "新建").clicked() {
                            self.new_project();
                        }
                    });
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("工程名").color(weak()));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.project.name).desired_width(220.0),
                    );
                });
                if let Some(p) = &self.project_path {
                    ui.label(
                        RichText::new(format!("文件：{}", p.display()))
                            .color(weak())
                            .size(11.0),
                    );
                } else {
                    ui.label(
                        RichText::new("尚未保存（保存后自动生成相对 DBC 路径）")
                            .color(weak())
                            .size(11.0),
                    );
                }
                ui.add_space(8.0);
                let cantp_groups: usize =
                    self.project.can_tp.iter().map(|c| c.groups.len()).sum();
                let cantp_summary = if self.project.can_tp.is_empty() {
                    "尚未配置".to_string()
                } else {
                    format!(
                        "已配置 {} 条 · {} 组 ID",
                        self.project.can_tp.len(),
                        cantp_groups
                    )
                };
                let cantp_wide = ui.available_width() >= 420.0;
                let cantp_tip = "配置 ISO 15765-2 请求/响应 ID（每条最多 3 组）后，Trace 将显示 SF/FF/CF/FC 标记并自动重组多帧报文";
                ui.horizontal(|ui| {
                    ui.label(RichText::new("CAN-TP 诊断").strong())
                        .on_hover_text(cantp_tip);
                    if cantp_wide {
                        ui.label(RichText::new(&cantp_summary).color(weak()).size(11.5))
                            .on_hover_text(cantp_tip);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if flat_btn(ui, "CAN-TP 配置…", false)
                            .on_hover_text("配置 ISO 15765-2 请求/响应 ID 与通道")
                            .clicked()
                        {
                            self.open_cantp_dialog();
                        }
                    });
                });
                if !cantp_wide {
                    ui.label(RichText::new(&cantp_summary).color(weak()).size(11.5))
                        .on_hover_text(cantp_tip);
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("总线与日志通道").strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if flat_btn(ui, "重新加载全部 DBC", false)
                            .on_hover_text("重新读取当前工程内全部 DBC 文件")
                            .clicked()
                        {
                            self.reload_all_dbs();
                            self.status = "DBC 已重新加载".into();
                        }
                        if flat_btn(ui, "添加通道", false)
                            .on_hover_text("添加新的 CAN / CAN FD / ETH 通道")
                            .clicked()
                        {
                            self.add_bus_error.clear();
                            self.show_add_bus = true;
                        }
                    });
                });
                let kind_chs = |kind: BusKind| -> (usize, String) {
                    let list: Vec<String> = self
                        .project
                        .buses
                        .iter()
                        .filter(|b| b.kind == kind)
                        .map(|b| format!("CH{}", b.channel))
                        .collect();
                    (list.len(), list.join("、"))
                };
                let (can_n, can_chs) = kind_chs(BusKind::Can);
                let (canfd_n, canfd_chs) = kind_chs(BusKind::CanFd);
                let (eth_n, eth_chs) = kind_chs(BusKind::Eth);
                let total_n = can_n + canfd_n + eth_n;
                let all_chs = self
                    .project
                    .buses
                    .iter()
                    .map(|b| format!("{} CH{}", b.kind.label(), b.channel))
                    .collect::<Vec<_>>()
                    .join("、");
                let metrics = [
                    (
                        "当前通道数量",
                        total_n,
                        if all_chs.is_empty() {
                            "当前工程暂无通道".to_string()
                        } else {
                            format!("全部通道：{all_chs}")
                        },
                    ),
                    (
                        "CAN 通道数量",
                        can_n,
                        if can_chs.is_empty() {
                            "CAN：暂无通道".to_string()
                        } else {
                            format!("CAN：{can_chs}")
                        },
                    ),
                    (
                        "CAN FD 通道数量",
                        canfd_n,
                        if canfd_chs.is_empty() {
                            "CAN FD：暂无通道".to_string()
                        } else {
                            format!("CAN FD：{canfd_chs}")
                        },
                    ),
                    (
                        "ETH 通道数量",
                        eth_n,
                        if eth_chs.is_empty() {
                            "ETH：暂无通道".to_string()
                        } else {
                            format!("ETH：{eth_chs}")
                        },
                    ),
                ];
                egui::Frame::new()
                    .fill(card_bg())
                    .stroke(Stroke::new(1.0, border()))
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        let wide = ui.available_width() >= 410.0;
                        let cols = if wide { 4 } else { 2 };
                        let short_labels = ["当前通道", "CAN 数量", "CAN FD 数量", "ETH 数量"];
                        egui::Grid::new("project_channel_summary")
                            .num_columns(cols)
                            .spacing([18.0, 6.0])
                            .show(ui, |ui| {
                                for (i, (label, n, tip)) in metrics.iter().enumerate() {
                                    let shown = if wide { *label } else { short_labels[i] };
                                    ui.vertical(|ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(shown).color(weak()).size(11.0),
                                            )
                                            .wrap_mode(egui::TextWrapMode::Extend),
                                        );
                                        ui.label(
                                            RichText::new(n.to_string())
                                                .color(accent())
                                                .strong()
                                                .size(15.0),
                                        );
                                    })
                                    .response
                                    .on_hover_text(tip.clone());
                                    if (i + 1) % cols == 0 {
                                        ui.end_row();
                                    }
                                }
                            });
                    });
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(
                            "通道号与日志中的通道号一致（1 起；如 ASC 首列 Ch 值为 1 时填 CH1）；修改后立即重新绑定 DBC 与解码。",
                        )
                        .color(weak())
                        .size(11.0),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);

                let mut buses = self.project.buses.clone();
                let base = self.project_path.clone();
                let log_counts: HashMap<u8, usize> = self
                    .log
                    .as_ref()
                    .map(|l| l.channel_counts.clone())
                    .unwrap_or_default();
                let has_log = self.log.is_some();
                let mut db_status: Vec<(Option<String>, Option<String>)> =
                    Vec::with_capacity(buses.len());
                for bus in &buses {
                    let mut ok = None;
                    let mut err = None;
                    if bus.kind != BusKind::Eth {
                        if let Some(e) = self.db_errors.get(&bus.channel) {
                            err = Some(e.clone());
                        } else if let Some(db) = self.dbs.get(&bus.channel) {
                            let sig_n: usize = db.messages.iter().map(|m| m.signals.len()).sum();
                            ok = Some(format!("{} 报文 / {} 信号", db.messages.len(), sig_n));
                        }
                    }
                    db_status.push((ok, err));
                }
                let dup_channels: HashSet<(u8, bool)> = {
                    let mut seen = HashSet::new();
                    let mut dup = HashSet::new();
                    for b in &self.project.buses {
                        let key = (b.channel, b.kind == BusKind::Eth);
                        if !seen.insert(key) {
                            dup.insert(key);
                        }
                    }
                    dup
                };

                let mut remove_idx: Option<usize> = None;
                let mut edited = false;
                let mut open_dbc_path: Option<PathBuf> = None;
                (|ui: &mut egui::Ui| {
                        for (i, bus) in buses.iter_mut().enumerate() {
                            let card = egui::Frame::new()
                                .fill(card_bg())
                                .stroke(Stroke::new(1.0, border()))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::same(8));
                            card.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("#{}", i + 1))
                                            .color(weak())
                                            .monospace()
                                            .size(11.0),
                                    );
                                    if ui
                                        .add(
                                            egui::TextEdit::singleline(&mut bus.name)
                                                .desired_width(112.0)
                                                .hint_text("总线名"),
                                        )
                                        .changed()
                                    {
                                        edited = true;
                                    }
                                    ui.label(RichText::new("通道").color(weak()).size(11.0));
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut bus.channel)
                                                .range(1..=64)
                                                .speed(0.1)
                                                .prefix("CH"),
                                        )
                                        .on_hover_text("日志中实际使用的通道号（1 起）")
                                        .changed()
                                    {
                                        edited = true;
                                    }
                                    let old_kind = bus.kind;
                                    egui::ComboBox::from_id_salt(("bus_kind_edit", i))
                                        .width(76.0)
                                        .popup_style(egui::containers::menu::menu_style.into())
                                        .selected_text(bus.kind.label())
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(
                                                &mut bus.kind,
                                                BusKind::Can,
                                                "CAN",
                                            );
                                            ui.selectable_value(
                                                &mut bus.kind,
                                                BusKind::CanFd,
                                                "CAN FD",
                                            );
                                            ui.selectable_value(
                                                &mut bus.kind,
                                                BusKind::Eth,
                                                "ETH",
                                            );
                                        });
                                    if bus.kind != old_kind {
                                        edited = true;
                                    }
                                    if ui
                                        .with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            mini_btn(ui, "移除", err_red()).clicked()
                                        })
                                        .inner
                                    {
                                        remove_idx = Some(i);
                                    }
                                });
                                ui.horizontal(|ui| {
                                    let fname = bus.dbc.as_ref().map(|d| {
                                        d.rsplit('/').next().unwrap_or(d).to_string()
                                    });
                                    match &fname {
                                        Some(n) => {
                                            ui.label(
                                                RichText::new(n).monospace().size(12.0),
                                            );
                                        }
                                        None => {
                                            ui.label(
                                                RichText::new("未绑定 DBC")
                                                    .color(weak())
                                                    .size(12.0),
                                            );
                                        }
                                    }
                                    if mini_btn(ui, "选择…", accent()).clicked() {
                                        if let Some(p) = rfd::FileDialog::new()
                                            .add_filter("DBC", &["dbc"])
                                            .pick_file()
                                        {
                                            bus.dbc = Some(match &base {
                                                Some(pp) => Project::relativize(pp, &p),
                                                None => p.to_string_lossy().replace('\\', "/"),
                                            });
                                            edited = true;
                                        }
                                    }
                                    if fname.is_some()
                                        && mini_btn(ui, "打开", accent())
                                            .on_hover_text("用 DBC Editor 打开该 DBC")
                                            .clicked()
                                    {
                                        if let Some(rel) = &bus.dbc {
                                            let resolved = match &base {
                                                Some(pp) => self.project.resolve_dbc(pp, rel),
                                                None => PathBuf::from(rel),
                                            };
                                            open_dbc_path = Some(resolved);
                                        }
                                    }
                                    if fname.is_some() && mini_btn(ui, "清除", weak()).clicked() {
                                        bus.dbc = None;
                                        edited = true;
                                    }
                                });
                                ui.horizontal_wrapped(|ui| {
                                    let (ok, err) = &db_status[i];
                                    if let Some(e) = err {
                                        ui.label(RichText::new(e).color(err_red()).size(11.0));
                                    } else if let Some(o) = ok {
                                        ui.label(
                                            RichText::new(format!("DBC OK：{o}"))
                                                .color(ok_green())
                                                .size(11.0),
                                        );
                                    } else if bus.kind == BusKind::Eth && bus.dbc.is_none() {
                                        ui.label(
                                            RichText::new("ETH 总线无需 DBC")
                                                .color(weak())
                                                .size(11.0),
                                        );
                                    }
                                    if dup_channels.contains(&(bus.channel, bus.kind == BusKind::Eth)) {
                                        ui.label(
                                            RichText::new(format!(
                                                "通道 {} 重复，请改为不同通道",
                                                bus.channel
                                            ))
                                            .color(err_red())
                                            .size(11.0),
                                        );
                                    }
                                    if has_log {
                                        let cnt = *log_counts.get(&bus.channel).unwrap_or(&0);
                                        if cnt > 0 {
                                            ui.label(
                                                RichText::new(format!(
                                                    "日志中 CH{} 共 {} 帧",
                                                    bus.channel, cnt
                                                ))
                                                .color(ok_green())
                                                .size(11.0),
                                            );
                                        } else {
                                            ui.label(
                                                RichText::new(format!(
                                                    "日志中 CH{} 无帧",
                                                    bus.channel
                                                ))
                                                .color(warn())
                                                .size(11.0),
                                            );
                                        }
                                    }
                                });
                            });
                            ui.add_space(6.0);
                        }
                })(ui);

                if edited {
                    self.project.buses = buses;
                    self.commit_bus_config();
                }
                if let Some(i) = remove_idx {
                    if i < self.project.buses.len() {
                        let removed = self.project.buses.remove(i);
                        self.sync_dbs();
                        self.rebuild_catalog();
                        self.rebuild_stat_rows();
                        self.series_dirty = true;
                        self.mark_all_traces_dirty();
                        self.status =
                            format!("已移除总线 {}（CH{}）", removed.name, removed.channel);
                    }
                }
                if let Some(p) = open_dbc_path {
                    self.open_dbc_editor(Some(p));
                }

                if let Some(log) = &self.log {
                    let configured: HashSet<u8> =
                        self.project.buses.iter().map(|b| b.channel).collect();
                    let mut unmapped: Vec<(u8, usize)> = log
                        .channel_counts
                        .iter()
                        .filter(|(c, _)| !configured.contains(c))
                        .map(|(c, n)| (*c, *n))
                        .collect();
                    unmapped.sort();
                    if !unmapped.is_empty() {
                        let text = format!(
                            "日志中存在未配置总线的通道：{}",
                            unmapped
                                .iter()
                                .map(|(c, n)| format!("CH{c}({n} 帧)"))
                                .collect::<Vec<_>>()
                                .join("、")
                        );
                        ui.add(egui::Label::new(RichText::new(text).color(warn()).size(11.0)).wrap());
                    }
                }

                    });
            });

        if self.show_add_bus {
            let mut open = true;
            let mut cancel = false;
            let mut confirm = false;
            egui::Window::new("添加通道")
                .open(&mut open)
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .default_width(430.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ui.ctx(), |ui| {
                    ui.label(
                        RichText::new("通道设置")
                            .strong()
                            .color(accent())
                            .size(13.0),
                    );
                    ui.add_space(4.0);
                    egui::Grid::new("add_bus_form")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("名称").color(weak()).size(12.0));
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut self.new_bus_name)
                                        .desired_width(260.0)
                                        .hint_text("例如 Powertrain"),
                                )
                                .changed()
                            {
                                self.add_bus_error.clear();
                            }
                            ui.end_row();

                            ui.label(RichText::new("通道号").color(weak()).size(12.0));
                            if ui
                                .add(
                                    egui::DragValue::new(&mut self.new_bus_channel)
                                        .range(1..=64)
                                        .speed(0.1)
                                        .prefix("CH"),
                                )
                                .on_hover_text("日志中实际使用的通道号（1 起）")
                                .changed()
                            {
                                self.add_bus_error.clear();
                            }
                            ui.end_row();

                            ui.label(RichText::new("类型").color(weak()).size(12.0));
                            let old_kind = self.new_bus_kind;
                            egui::ComboBox::from_id_salt("add_bus_kind")
                                .width(120.0)
                                .popup_style(egui::containers::menu::menu_style.into())
                                .selected_text(self.new_bus_kind.label())
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.new_bus_kind,
                                        BusKind::Can,
                                        "CAN",
                                    );
                                    ui.selectable_value(
                                        &mut self.new_bus_kind,
                                        BusKind::CanFd,
                                        "CAN FD",
                                    );
                                    ui.selectable_value(
                                        &mut self.new_bus_kind,
                                        BusKind::Eth,
                                        "ETH",
                                    );
                                });
                            if self.new_bus_kind != old_kind {
                                self.add_bus_error.clear();
                            }
                            ui.end_row();

                            ui.label(RichText::new("DBC").color(weak()).size(12.0));
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    if flat_btn(ui, "选择 DBC…", false).clicked() {
                                        if let Some(p) = rfd::FileDialog::new()
                                            .add_filter("DBC", &["dbc"])
                                            .pick_file()
                                        {
                                            self.new_bus_dbc = Some(p);
                                            self.add_bus_error.clear();
                                        }
                                    }
                                    if self.new_bus_dbc.is_some()
                                        && flat_btn(ui, "清除", false).clicked()
                                    {
                                        self.new_bus_dbc = None;
                                        self.add_bus_error.clear();
                                    }
                                });
                                match self.new_bus_dbc.as_ref().map(|p| {
                                    p.file_name()
                                        .unwrap_or_default()
                                        .to_string_lossy()
                                        .to_string()
                                }) {
                                    Some(n) => {
                                        ui.label(
                                            RichText::new(n).monospace().size(12.0),
                                        );
                                    }
                                    None => {
                                        ui.label(
                                            RichText::new(if self.new_bus_kind
                                                == BusKind::Eth
                                            {
                                                "未选择 DBC（ETH 总线无需 DBC）"
                                            } else {
                                                "未选择 DBC"
                                            })
                                            .color(weak())
                                            .size(11.5),
                                        );
                                    }
                                }
                            });
                            ui.end_row();
                        });
                    if !self.add_bus_error.is_empty() {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(&self.add_bus_error)
                                .color(err_red())
                                .size(11.5),
                        );
                    }
                    ui.add_space(8.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if flat_btn(ui, "添加", true).clicked() {
                                confirm = true;
                            }
                            if flat_btn(ui, "取消", false).clicked() {
                                cancel = true;
                            }
                        });
                    });
                });
            if confirm {
                match self.add_bus() {
                    Ok(()) => {
                        self.show_add_bus = false;
                        self.add_bus_error.clear();
                    }
                    Err(e) => self.add_bus_error = e,
                }
            } else if cancel || !open {
                self.show_add_bus = false;
                self.add_bus_error.clear();
            }
        }

        if self.show_cantp_dialog {
            let mut open = true;
            let mut cancel = false;
            let mut save = false;
            let mut add_cfg = false;
            let mut remove_idx: Option<usize> = None;
            egui::Window::new("CAN-TP 配置")
                .open(&mut open)
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .default_width(700.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ui.ctx(), |ui| {
                    ui.label(
                        RichText::new("ISO 15765-2 传输层配置")
                            .strong()
                            .color(accent())
                            .size(13.0),
                    );
                    ui.label(
                        RichText::new("每条配置对应一个通道与 11/29 位寻址类型，最多 3 组请求/响应 ID；第 1 组必填，其余整行可留空。功能寻址 ID 可留空且允许多组共用。")
                            .color(weak())
                            .size(11.0),
                    );
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical()
                        .id_salt("cantp_cfg_scroll")
                        .max_height(430.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for (ci, d) in self.cantp_edit.iter_mut().enumerate() {
                                let ext = d.extended;
                                egui::Frame::new()
                                    .fill(card_bg())
                                    .stroke(Stroke::new(1.0, border()))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(Margin::same(8))
                                    .show(ui, |ui| {
                                        ui.horizontal_wrapped(|ui| {
                                            if ui.checkbox(&mut d.enabled, "").changed() {
                                                self.cantp_dialog_error.clear();
                                            }
                                            ui.label(
                                                RichText::new("启用").color(weak()).size(11.5),
                                            );
                                            ui.label(
                                                RichText::new("名称").color(weak()).size(11.5),
                                            );
                                            if ui
                                                .add(
                                                    egui::TextEdit::singleline(&mut d.name)
                                                        .desired_width(140.0)
                                                        .hint_text(format!("CAN-TP {}", ci + 1)),
                                                )
                                                .changed()
                                            {
                                                self.cantp_dialog_error.clear();
                                            }
                                            ui.label(
                                                RichText::new("通道").color(weak()).size(11.5),
                                            );
                                            if ui
                                                .add(
                                                    egui::DragValue::new(&mut d.channel)
                                                        .range(1..=64)
                                                        .speed(0.1)
                                                        .prefix("CH"),
                                                )
                                                .changed()
                                            {
                                                self.cantp_dialog_error.clear();
                                            }
                                            if ui
                                                .checkbox(&mut d.extended, "29 位扩展帧")
                                                .on_hover_text(
                                                    "不勾选为 11 位标准帧（ID ≤ 7FF）；勾选为 29 位扩展帧（ID ≤ 1FFFFFFF）",
                                                )
                                                .changed()
                                            {
                                                self.cantp_dialog_error.clear();
                                            }
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if mini_btn(ui, "移除", err_red()).clicked()
                                                    {
                                                        remove_idx = Some(ci);
                                                    }
                                                },
                                            );
                                        });
                                        ui.add_space(4.0);
                                        egui::Grid::new(egui::Id::new((
                                            "cantp_cfg_groups",
                                            ci,
                                        )))
                                        .num_columns(4)
                                        .spacing([8.0, 4.0])
                                        .show(ui, |ui| {
                                            for h in [
                                                "组",
                                                "请求 ID (hex)",
                                                "响应 ID (hex)",
                                                "功能寻址 ID（可选）",
                                            ] {
                                                ui.label(
                                                    RichText::new(h)
                                                        .color(weak())
                                                        .size(11.0),
                                                );
                                            }
                                            ui.end_row();
                                            for (gi, g) in d.groups.iter_mut().enumerate() {
                                                let mandatory = gi == 0;
                                                ui.label(
                                                    RichText::new(format!(
                                                        "第 {}{}",
                                                        gi + 1,
                                                        if mandatory { "组 *" } else { "组" }
                                                    ))
                                                    .size(11.5)
                                                    .color(if mandatory { fg() } else { weak() }),
                                                );
                                                if ui
                                                    .add_sized(
                                                        [140.0, 22.0],
                                                        egui::TextEdit::singleline(&mut g.req)
                                                            .hint_text(if ext {
                                                                "如 18DA00F1"
                                                            } else {
                                                                "如 7E0"
                                                            })
                                                            .font(egui::TextStyle::Monospace),
                                                    )
                                                    .changed()
                                                {
                                                    self.cantp_dialog_error.clear();
                                                }
                                                if ui
                                                    .add_sized(
                                                        [140.0, 22.0],
                                                        egui::TextEdit::singleline(&mut g.resp)
                                                            .hint_text(if ext {
                                                                "如 18DAF100"
                                                            } else {
                                                                "如 7E8"
                                                            })
                                                            .font(egui::TextStyle::Monospace),
                                                    )
                                                    .changed()
                                                {
                                                    self.cantp_dialog_error.clear();
                                                }
                                                if ui
                                                    .add_sized(
                                                        [140.0, 22.0],
                                                        egui::TextEdit::singleline(&mut g.func)
                                                            .hint_text("可选，留空不启用")
                                                            .font(egui::TextStyle::Monospace),
                                                    )
                                                    .changed()
                                                {
                                                    self.cantp_dialog_error.clear();
                                                }
                                                ui.end_row();
                                            }
                                        });
                                    });
                                ui.add_space(6.0);
                            }
                            if self.cantp_edit.is_empty() {
                                ui.label(
                                    RichText::new("当前没有 CAN-TP 配置，点击下方「添加配置」开始。")
                                        .color(weak())
                                        .size(11.5),
                                );
                            }
                        });
                    if !self.cantp_dialog_error.is_empty() {
                        ui.add_space(4.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(&self.cantp_dialog_error)
                                    .color(err_red())
                                    .size(11.5),
                            )
                            .wrap(),
                        );
                    }
                    ui.add_space(8.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        if flat_btn(ui, "添加配置", false).clicked() {
                            add_cfg = true;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if flat_btn(ui, "保存", true).clicked() {
                                save = true;
                            }
                            if flat_btn(ui, "取消", false).clicked() {
                                cancel = true;
                            }
                        });
                    });
                });
            if add_cfg {
                let ch = self
                    .project
                    .buses
                    .iter()
                    .find(|b| b.kind != BusKind::Eth)
                    .map(|b| b.channel)
                    .unwrap_or(1);
                let name = format!("CAN-TP {}", self.cantp_edit.len() + 1);
                self.cantp_edit.push(CanTpDraft::blank(name, ch));
                self.cantp_dialog_error.clear();
            }
            if let Some(i) = remove_idx {
                if i < self.cantp_edit.len() {
                    self.cantp_edit.remove(i);
                    self.cantp_dialog_error.clear();
                }
            }
            if save {
                match self.commit_cantp_configs() {
                    Ok(()) => {
                        self.show_cantp_dialog = false;
                        self.cantp_dialog_error.clear();
                    }
                    Err(e) => self.cantp_dialog_error = e,
                }
            } else if cancel || !open {
                self.show_cantp_dialog = false;
                self.cantp_dialog_error.clear();
            }
        }

    }

    // ---------- trace window ----------

    fn mdi_area(&mut self, ui: &mut egui::Ui) {
        let cur = self.active_desktop;
        let detached = self
            .desktops
            .get(cur)
            .map(|d| d.detached)
            .unwrap_or(false);
        if detached {
            let name = self.desktops[cur].name.clone();
            let mut focus = false;
            let mut dock = false;
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(bg())
                        .inner_margin(Margin::same(0)),
                )
                .show(ui, |ui| {
                    ui.add_space(150.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(format!("{name} 已在独立窗口打开"))
                                .size(16.0)
                                .color(weak()),
                        );
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let w = ui.available_width();
                            ui.add_space((w * 0.5 - 112.0).max(0.0));
                            if flat_btn(ui, "聚焦独立窗口", true).clicked() {
                                focus = true;
                            }
                            if flat_btn(ui, "合回主窗口", false).clicked() {
                                dock = true;
                            }
                        });
                    });
                });
            if focus {
                ui.ctx().send_viewport_cmd_to(
                    egui::ViewportId::from_hash_of(("desktop_detach", cur)),
                    egui::ViewportCommand::Focus,
                );
            }
            if dock {
                self.dock_desktop(cur);
            }
            return;
        }
        self.mdi_render(ui, cur);
    }

    fn detached_viewports(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let ids: Vec<usize> = self
            .desktops
            .iter()
            .enumerate()
            .filter(|(_, d)| d.detached)
            .map(|(i, _)| i)
            .collect();
        for idx in ids {
            let Some(d) = self.desktops.get(idx) else {
                continue;
            };
            let name = d.name.clone();
            let pos = d.detached_pos;
            let size = d.detached_size;
            let vid = egui::ViewportId::from_hash_of(("desktop_detach", idx));
            let first = !self.detached_init.contains(&idx);
            let mut builder = egui::ViewportBuilder::default()
                .with_title(format!("CANLog Studio - {name}"))
                .with_min_inner_size([600.0, 400.0]);
            if first {
                builder = builder
                    .with_inner_size(
                        size.map(|s| egui::vec2(s[0].max(600.0), s[1].max(400.0)))
                            .unwrap_or_else(|| egui::vec2(1100.0, 720.0)),
                    );
                if let Some(p) = pos {
                    builder = builder.with_position(egui::pos2(p[0], p[1]));
                }
            }
            ctx.show_viewport_immediate(vid, builder, |ui, _class| {
                self.detached_ui(ui, idx);
            });
            self.detached_init.insert(idx);
        }
    }

    fn detached_ui(&mut self, ui: &mut egui::Ui, desk: usize) {
        let ctx = ui.ctx().clone();
        setup_theme(&ctx, self.ui_theme);
        // 分离窗口也是独立原生窗口，同样需要显示后再补发几次标题栏主题
        let t = ctx.input(|i| i.time);
        let st = self.detached_theme_resend.entry(desk).or_insert((0, t, -1.0));
        st.0 = st.0.saturating_add(1);
        let resend = st.0 <= 4 || (t - st.1 <= 1.5 && (st.2 < 0.0 || t - st.2 >= 0.25));
        if resend {
            st.2 = t;
            let sys = if self.ui_theme == UiTheme::Light {
                egui::SystemTheme::Light
            } else {
                egui::SystemTheme::Dark
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(sys));
            if t - st.1 <= 1.5 {
                ctx.request_repaint_after(std::time::Duration::from_millis(120));
            }
        }
        let close_req = ctx.input(|i| i.viewport().close_requested());
        let mut dock = close_req;
        let name = self
            .desktops
            .get(desk)
            .map(|d| d.name.clone())
            .unwrap_or_default();
        egui::Panel::top(egui::Id::new(("detach_top", desk)))
            .frame(
                egui::Frame::new()
                    .fill(header_bg())
                    .inner_margin(Margin::symmetric(10, 6)),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
                ui.horizontal(|ui| {
                    paint_brand(ui);
                    ui.label(
                        RichText::new(format!("CANLog Studio · {name}"))
                            .size(14.0)
                            .strong()
                            .color(fg()),
                    );
                    vsep(ui, 16.0);
                    let desk_wins = self
                        .desktops
                        .get(desk)
                        .map(|d| d.wins.clone())
                        .unwrap_or_default();
                    {
                        let kind = WinKind::Project;
                        let on = desk_wins
                            .get(kind.idx())
                            .map(|w| w.open)
                            .unwrap_or(false);
                        if win_chip(ui, kind.title(), on).clicked() {
                            self.set_win_open_at(desk, kind, !on);
                        }
                    }
                    let trace_open = (0..MAX_TRACE_INSTANCES)
                        .filter(|&s| {
                            self.instance_exists(WinKind::Trace(s as u8))
                                && desk_wins
                                    .get(WinKind::Trace(s as u8).idx())
                                    .map(|w| w.open)
                                    .unwrap_or(false)
                        })
                        .count();
                    let tlabel = if trace_open > 0 {
                        format!("Trace ({trace_open})")
                    } else {
                        "Trace".into()
                    };
                    top_menu_resp(ui, &tlabel, |ui| self.trace_menu_body(ui, desk));
                    let graphics_open = (0..MAX_GRAPHICS_INSTANCES)
                        .filter(|&s| {
                            self.instance_exists(WinKind::Graphics(s as u8))
                                && desk_wins
                                    .get(WinKind::Graphics(s as u8).idx())
                                    .map(|w| w.open)
                                    .unwrap_or(false)
                        })
                        .count();
                    let glabel = if graphics_open > 0 {
                        format!("Graphics ({graphics_open})")
                    } else {
                        "Graphics".into()
                    };
                    top_menu_resp(ui, &glabel, |ui| self.graphics_menu_body(ui, desk));
                    {
                        let kind = WinKind::Stats;
                        let on = desk_wins
                            .get(kind.idx())
                            .map(|w| w.open)
                            .unwrap_or(false);
                        if win_chip(ui, kind.short_label(), on).clicked() {
                            self.set_win_open_at(desk, kind, !on);
                        }
                    }
                    vsep(ui, 16.0);
                    top_menu_resp(ui, "布局", |ui| self.layout_menu_body_for(ui, desk))
                        .on_hover_text("当前桌面子窗口的一键分屏排列");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ghost_btn(ui, "合回主窗口")
                            .on_hover_text("关闭独立窗口，把该桌面合回主窗口")
                            .clicked()
                        {
                            dock = true;
                        }
                    });
                });
            });
        self.mdi_render(ui, desk);
        self.handle_external_file_drops(&ctx, desk);
        self.show_toast(&ctx);
        if dock {
            self.dock_desktop(desk);
            return;
        }
        let inner = ctx.input(|i| i.viewport().inner_rect);
        let outer = ctx.input(|i| i.viewport().outer_rect);
        if let (Some(ir), Some(o)) = (inner, outer) {
            let sz = [ir.width().max(300.0), ir.height().max(200.0)];
            let p = [o.min.x, o.min.y];
            let prev = self.detached_prev_rect.insert(desk, (p, sz));
            let stable = prev.map_or(false, |(pp, ps)| {
                (pp[0] - p[0]).abs() < 0.01
                    && (pp[1] - p[1]).abs() < 0.01
                    && (ps[0] - sz[0]).abs() < 0.01
                    && (ps[1] - sz[1]).abs() < 0.01
            });
            if stable {
                let mut changed = false;
                if let Some(d) = self.desktops.get_mut(desk) {
                    if d.detached_size.map_or(true, |s| {
                        (s[0] - sz[0]).abs() > 0.5 || (s[1] - sz[1]).abs() > 0.5
                    }) {
                        d.detached_size = Some(sz);
                        changed = true;
                    }
                    if d.detached_pos.map_or(true, |q| {
                        (q[0] - p[0]).abs() > 0.5 || (q[1] - p[1]).abs() > 0.5
                    }) {
                        d.detached_pos = Some(p);
                        changed = true;
                    }
                }
                if changed {
                    self.save_settings();
                }
            }
        }
    }

    fn add_signal_to_graphics_slot(&mut self, slot: usize, key: SignalKey) -> bool {
        if self.catalog.is_empty() && !self.dbs.is_empty() {
            self.rebuild_catalog();
        }
        if slot == 0 {
            let existed = self.selected_signals.contains(&key);
            self.graph_add_signal(key);
            self.series_dirty = true;
            return !existed;
        }
        if slot >= MAX_GRAPHICS_INSTANCES {
            return false;
        }
        if self.extra_graphics[slot].is_none() {
            self.extra_graphics[slot] = Some(GraphicsState::default());
        }
        let saved = self.take_graphics_work();
        let st = self.extra_graphics[slot].take().unwrap_or_default();
        self.put_graphics_work(st);
        let existed = self.selected_signals.contains(&key);
        self.graph_add_signal(key);
        self.series_dirty = true;
        self.extra_graphics[slot] = Some(self.take_graphics_work());
        self.put_graphics_work(saved);
        !existed
    }

    fn mdi_window_at(&self, ctx: &egui::Context, desk: usize, pos: egui::Pos2) -> Option<WinKind> {
        let top_layer = ctx.layer_id_at(pos);
        let mut fallback = None;
        for kind in WIN_KINDS {
            let Some(rect) = self.mdi_rects.get(&(desk, kind.idx())) else {
                continue;
            };
            if !rect.contains(pos) {
                continue;
            }
            let want = egui::LayerId::new(
                egui::Order::Middle,
                egui::Id::new(("mdi_win", desk, kind.key())),
            );
            if top_layer == Some(want) {
                return Some(kind);
            }
            fallback = Some(kind);
        }
        fallback
    }

    fn handle_external_file_drops(&mut self, ctx: &egui::Context, desk: usize) {
        let (hovered, dropped): (Vec<PathBuf>, Vec<PathBuf>) = ctx.input(|i| {
            (
                i.raw
                    .hovered_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect(),
                i.raw
                    .dropped_files
                    .iter()
                    .map(|f| f.path().to_path_buf())
                    .collect(),
            )
        });
        if hovered.is_empty() && dropped.is_empty() {
            return;
        }
        let pos = external_cursor_egui_pos(ctx).or_else(|| {
            ctx.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.latest_pos()))
        });
        let target = pos.and_then(|p| self.mdi_window_at(ctx, desk, p));
        if !hovered.is_empty() {
            // 外部文件拖入期间收不到鼠标移动事件，需要持续重绘以让高亮跟随光标
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
            if let Some(kind) = target {
                if matches!(kind, WinKind::Trace(_) | WinKind::Graphics(_)) {
                    if let Some(rect) = self.mdi_rects.get(&(desk, kind.idx())).copied() {
                        let sub = if hovered.len() == 1 {
                            hovered[0]
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default()
                        } else {
                            format!("共 {} 个文件", hovered.len())
                        };
                        paint_drop_overlay(
                            ctx,
                            rect,
                            (desk, kind.key()),
                            "松开以加载日志",
                            &sub,
                        );
                    }
                }
            }
        }
        if dropped.is_empty() {
            return;
        }
        self.apply_log_drop(desk, target, dropped);
    }

    fn apply_log_drop(&mut self, _desk: usize, target: Option<WinKind>, dropped: Vec<PathBuf>) {
        let accept = matches!(target, Some(WinKind::Trace(_) | WinKind::Graphics(_)));
        if !accept {
            self.status = "请把日志文件拖到 Trace 或 Graphics 窗口内加载".into();
            return;
        }
        let mut valid: Vec<PathBuf> = Vec::new();
        let mut ignored = 0usize;
        for p in dropped {
            if is_supported_log_path(&p) {
                valid.push(p);
            } else {
                ignored += 1;
            }
        }
        if valid.is_empty() {
            self.status =
                "仅支持拖入日志文件（.asc / .blf / .csv / .pcap / .pcapng / .cap）".into();
            return;
        }
        self.open_log_paths(valid);
        if ignored > 0 && self.status.starts_with("已加载") {
            self.status
                .push_str(&format!("；已忽略 {} 个非日志文件", ignored));
        }
    }

    fn mdi_render(&mut self, ui: &mut egui::Ui, cur: usize) {
        self.mdi_rects.retain(|&(d, _), _| d != cur);
        let is_main = cur == self.active_desktop
            && !self
                .desktops
                .get(cur)
                .map(|d| d.detached)
                .unwrap_or(false);
        let any_open = self
            .desktops
            .get(cur)
            .map(|d| d.wins.iter().any(|w| w.open))
            .unwrap_or(false);
        if !any_open {
            self.last_area.remove(&cur);
            if is_main {
                self.main_home(ui);
            } else {
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::new()
                            .fill(bg())
                            .inner_margin(Margin::same(0)),
                    )
                    .show(ui, |ui| {
                        ui.centered_and_justified(|ui| {
                            ui.label(
                                RichText::new("该桌面没有打开的子窗口：用上方开关打开").color(weak()),
                            );
                        });
                    });
            }
            return;
        }
        let mut area = egui::Rect::NOTHING;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(bg())
                    .inner_margin(Margin::same(0)),
            )
            .show(ui, |ui| {
                area = ui.available_rect_before_wrap();
                let hint = "右键桌面空白处或顶部「窗口」菜单打开子窗口 · 「布局」菜单可一键分屏排列 · 悬停窗口标题栏拖动 · 拖边缘缩放 · 点右上角 × 关闭";
                ui.painter().text(
                    egui::pos2(area.center().x, area.bottom() - 14.0),
                    egui::Align2::CENTER_BOTTOM,
                    hint,
                    FontId::proportional(11.0),
                    pal().hint,
                );
            });
        if area.width() < 100.0 {
            area = egui::Rect::from_min_size(
                self.desktop_rects
                    .get(&cur)
                    .map(|r| r.min)
                    .unwrap_or(egui::pos2(0.0, 0.0)),
                egui::vec2(1200.0, 700.0),
            );
        }
        self.desktop_rects.insert(cur, area);
        let cur_area = (area.width(), area.height());
        let prev_area = self.last_area.insert(cur, cur_area);
        // 桌面区域尺寸变化（主窗口最大化/全屏/还原）时，按比例缩放子窗口位置与尺寸，保持相对布局
        if let Some(p) = prev_area {
            if p.0 > 100.0
                && p.1 > 60.0
                && cur_area.0 > 100.0
                && cur_area.1 > 60.0
                && ((p.0 - cur_area.0).abs() > 1.0 || (p.1 - cur_area.1).abs() > 1.0)
            {
                let fx = cur_area.0 / p.0;
                let fy = cur_area.1 / p.1;
                let mut scaled: Vec<usize> = Vec::new();
                if let Some(d) = self.desktops.get_mut(cur) {
                    for (idx, w) in d.wins.iter_mut().enumerate() {
                        if !w.open {
                            continue;
                        }
                        w.pos[0] *= fx;
                        w.pos[1] *= fy;
                        w.size[0] *= fx;
                        w.size[1] *= fy;
                        scaled.push(idx);
                    }
                }
                for idx in &scaled {
                    self.mdi_force.insert((cur, *idx));
                }
                if !scaled.is_empty() {
                    self.mdi_layout_dirty = true;
                }
            }
        }
        if let Some((d, layout)) = self.pending_layout {
            if d == cur {
                self.pending_layout = None;
                self.apply_desktop_layout_for(cur, layout, true, true);
            }
        }
        // 桌面区域尺寸稳定变化后（主窗口缩放/最大化、分离窗口还原等），按上次应用的布局重排
        if area.width() > 100.0 && area.height() > 60.0 {
            if let Some(&layout) = self.layout_of.get(&cur) {
                let changed = self.layout_area.get(&cur).map_or(false, |&(law, lah)| {
                    (cur_area.0 - law).abs() > 1.0 || (cur_area.1 - lah).abs() > 1.0
                });
                if changed {
                    let stable = prev_area.map_or(false, |p| {
                        (p.0 - cur_area.0).abs() < 0.5 && (p.1 - cur_area.1).abs() < 0.5
                    });
                    if stable {
                        self.apply_desktop_layout_for(cur, layout, false, true);
                    } else {
                        ui.ctx().request_repaint();
                    }
                }
            }
        }
        let ctx = ui.ctx().clone();
        let mut open_list: Vec<(WinKind, [f32; 2], [f32; 2], bool)> = Vec::new();
        for kind in WIN_KINDS {
            let (open, pos, size) = match self.desktops.get(cur).and_then(|d| d.wins.get(kind.idx())) {
                Some(w) => (w.open, w.pos, w.size),
                None => continue,
            };
            if open {
                let forced = self.mdi_force.remove(&(cur, kind.idx()));
                open_list.push((kind, pos, size, forced));
            }
        }
        let mut layout_changed = false;
        let mut close_list: Vec<WinKind> = Vec::new();
        let mut manual_change = false;
        let mut signal_drop: Option<(WinKind, SignalKey)> = None;
        let (aw, ah) = (area.width().max(1.0), area.height().max(1.0));
        // egui 的 constrain_to 用上一帧的旧窗口尺寸夹取新位置，布局把大窗口移到角上会被推回中间；
        // 这里关闭 egui 约束，按当前目标尺寸自行夹取位置
        for (kind, pos, size, forced) in open_list {
            let sz = egui::vec2(size[0].max(300.0), size[1].max(180.0));
            let max_x = (aw - sz.x).max(0.0);
            let max_y = (ah - sz.y).max(0.0);
            let t_rel = [pos[0].clamp(0.0, max_x), pos[1].clamp(0.0, max_y)];
            let target = egui::pos2(area.left() + t_rel[0], area.top() + t_rel[1]);
            let mut open = true;
            let id = egui::Id::new(("mdi_win", cur, kind.key()));
            let win_frame = egui::Frame::window(&ui.style())
                .fill(panel_bg())
                .stroke(Stroke::new(1.0, pal().window_border))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(0));
            let title_frame = egui::Frame::new()
                .fill(header_bg())
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(10, 6));
            let (title_text, title_clickable, title_hover) = match kind {
                WinKind::Trace(_) | WinKind::Graphics(_) => match &self.log {
                    Some(log) => {
                        let first = log.first_source_name();
                        let short = short_log_name(&first, 28);
                        let multi = log.sources.len() > 1;
                        (
                            if multi {
                                format!(
                                    "{}  ·  日志: {}  ·  点击可查看更多",
                                    kind.title(),
                                    short
                                )
                            } else {
                                format!("{}  ·  日志: {}", kind.title(), short)
                            },
                            multi,
                            Some(format!(
                                "当前日志：{}（点击查看日志源列表）",
                                log.display_name()
                            )),
                        )
                    }
                    None => (kind.title().to_string(), false, None),
                },
                _ => (kind.title().to_string(), false, None),
            };
            let mut builder = egui::Window::new(title_text)
                .id(id)
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .movable(true)
                .constrain(false)
                .frame(win_frame)
                .title_frame(title_frame)
                .default_pos(target)
                .default_size(sz)
                .current_pos(target)
                .min_size(egui::vec2(300.0, 180.0));
            if forced {
                builder = builder.min_size(sz).max_size(sz);
            }
            let resp = builder.show(&ctx, |ui| match kind {
                WinKind::Project => self.project_window(ui),
                WinKind::Trace(n) => self.render_trace_backend(ui, n as usize),
                WinKind::Graphics(n) => self.render_graphics_backend(ui, n as usize),
                WinKind::Stats => self.stats_window(ui),
            });
            if let Some(hover) = title_hover {
                if let Some(title_resp) = ctx.read_response(id.with("__title_click")) {
                    let title_resp = title_resp.on_hover_text(hover);
                    if title_clickable {
                        if title_resp.hovered() {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if title_resp.clicked() {
                            self.toast = None;
                            self.show_log_sources = true;
                        }
                    }
                }
            }
            if let Some(ir) = resp {
                let rect = ir.response.rect;
                if !open {
                    close_list.push(kind);
                } else {
                    self.mdi_rects.insert((cur, kind.idx()), rect);
                    if matches!(kind, WinKind::Graphics(_)) && ir.response.container_contains_pointer() {
                        let released = ctx.input(|i| i.pointer.any_released());
                        if released {
                            if let Some(key) =
                                egui::DragAndDrop::take_payload::<SignalKey>(&ctx)
                            {
                                signal_drop = Some((kind, (*key).clone()));
                            }
                        } else if let Some(key) =
                            egui::DragAndDrop::payload::<SignalKey>(&ctx)
                        {
                            paint_drop_overlay(
                                &ctx,
                                rect,
                                (cur, kind.key()),
                                "松开以添加信号",
                                &key.sig_name,
                            );
                        }
                    }
                    let raw = [
                        rect.min.x - area.left(),
                        rect.min.y - area.top(),
                        rect.width(),
                        rect.height(),
                    ];
                    if !forced
                        && ((raw[0] - t_rel[0]).abs() > 1.5
                            || (raw[1] - t_rel[1]).abs() > 1.5
                            || (raw[2] - sz.x).abs() > 1.5
                            || (raw[3] - sz.y).abs() > 1.5)
                    {
                        manual_change = true;
                    }
                    let sz2 = [
                        rect.width().clamp(200.0, aw.max(200.0)),
                        rect.height().clamp(150.0, ah.max(150.0)),
                    ];
                    let rel = [
                        raw[0].clamp(0.0, (aw - sz2[0]).max(0.0)),
                        raw[1].clamp(0.0, (ah - sz2[1]).max(0.0)),
                    ];
                    if let Some(w) = self.desktops[cur].wins.get_mut(kind.idx()) {
                        if (w.pos[0] - rel[0]).abs() > 0.5
                            || (w.pos[1] - rel[1]).abs() > 0.5
                            || (w.size[0] - sz2[0]).abs() > 0.5
                            || (w.size[1] - sz2[1]).abs() > 0.5
                        {
                            w.pos = rel;
                            w.size = sz2;
                            layout_changed = true;
                        }
                    }
                }
            }
        }
        if let Some((kind, key)) = signal_drop {
            if let WinKind::Graphics(slot) = kind {
                let added = self.add_signal_to_graphics_slot(slot as usize, key.clone());
                self.pending_raise = Some((cur, kind.idx(), 3));
                self.status = if added {
                    format!("已添加信号 {} 到 {}", key.sig_name, kind.short_label())
                } else {
                    format!("信号 {} 已在 {} 中", key.sig_name, kind.short_label())
                };
            }
        }
        if let Some(key) = egui::DragAndDrop::payload::<SignalKey>(&ctx) {
            if let Some(pos) = ctx.input(|i| i.pointer.latest_pos().or_else(|| i.pointer.hover_pos())) {
                paint_drag_ghost(&ctx, pos, &format!("+ {}", key.sig_name));
            }
            ctx.request_repaint();
        }
        let had_close = !close_list.is_empty();
        for kind in close_list {
            if let Some(w) = self.desktops[cur].wins.get_mut(kind.idx()) {
                w.open = false;
            }
            layout_changed = true;
        }
        if manual_change {
            // 用户手动拖动/缩放过窗口后不再自动重排
            self.layout_of.remove(&cur);
            self.layout_area.remove(&cur);
        } else if had_close {
            if let Some(&layout) = self.layout_of.get(&cur) {
                self.apply_desktop_layout_for(cur, layout, false, true);
            }
        }
        if let Some((d, k, n)) = self.pending_raise {
            if d == cur {
                if let Some(kind) = WIN_KINDS.get(k) {
                    let layer = egui::LayerId::new(
                        egui::Order::Middle,
                        egui::Id::new(("mdi_win", cur, kind.key())),
                    );
                    ctx.move_to_top(layer);
                }
                // egui 在窗口首次显示的那一帧会自动把所有新窗口标为置顶，单次 move_to_top 会被同帧覆盖
                self.pending_raise = if n > 1 { Some((d, k, n - 1)) } else { None };
            }
        }
        if layout_changed {
            self.mdi_layout_dirty = true;
        }
    }

    fn trace_window(&mut self, ui: &mut egui::Ui) {
        if self.log.is_none() {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(bg()))
                .show(ui, |ui| {
                    ui.add_space(((ui.available_height() - 74.0) * 0.45).max(0.0));
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("尚未加载日志").color(weak()));
                        ui.label(
                            RichText::new("支持 ASC / BLF / CSV / PCAP / PCAPNG")
                                .color(weak())
                                .size(12.0),
                        );
                        ui.label(
                            RichText::new("也可以把日志文件直接拖到此窗口加载")
                                .color(weak())
                                .size(12.0),
                        );
                        ui.add_space(8.0);
                        if flat_btn(ui, "打开日志…", true).clicked() {
                            self.open_log();
                        }
                    });
                });
            return;
        }
        if self.cantp_dirty {
            self.ensure_cantp();
        }
        if self.filter_dirty {
            self.rebuild_filter();
        }
        if self.view_dirty {
            self.rebuild_view();
        }
        egui::Panel::top("trace_toolbar")
            .frame(
                egui::Frame::new()
                    .fill(header_bg())
                    .inner_margin(Margin::symmetric(10, 6)),
            )
            .show(ui, |ui| {
                self.trace_toolbar(ui);
            });
        if self.trace_time_window.is_some() || self.trace_window_locked {
            egui::Panel::top("trace_time_window_banner")
                .frame(
                    egui::Frame::new()
                        .fill(header_bg().lerp_to_gamma(accent(), 0.10))
                        .inner_margin(Margin::symmetric(10, 4)),
                )
                .show(ui, |ui| {
                    self.trace_window_banner(ui);
                });
        }
        let max_detail_h =
            (ui.available_height() - TRACE_DETAIL_TABLE_MIN_H).max(TRACE_DETAIL_MIN_H);
        let detail_h = self
            .trace_detail_height
            .clamp(TRACE_DETAIL_MIN_H, max_detail_h);
        egui::Panel::bottom("trace_detail")
            .resizable(false)
            .exact_size(detail_h)
            .frame(egui::Frame::new().fill(panel_bg()).inner_margin(Margin::same(0)))
            .show(ui, |ui| {
                self.trace_detail_splitter(ui, detail_h, max_detail_h);
                egui::ScrollArea::vertical()
                    .id_salt("trace_detail_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::new()
                            .inner_margin(Margin {
                                left: 10,
                                right: 10,
                                top: 2,
                                bottom: 10,
                            })
                            .show(ui, |ui| {
                                self.trace_detail(ui);
                            });
                    });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(bg()).inner_margin(Margin::same(0)))
            .show(ui, |ui| {
                self.trace_table(ui);
            });
        if self.show_preset_save {
            let ctx = ui.ctx().clone();
            let mut open = true;
            let mut do_save = false;
            let mut do_cancel = false;
            egui::Window::new("保存列配置")
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(&ctx, |ui| {
                    ui.label(RichText::new("配置名称").color(weak()).size(12.0));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.preset_name_edit)
                            .desired_width(220.0)
                            .hint_text("例如: 我的 CAN 列配置"),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if flat_btn(ui, "保存", true).clicked() {
                            do_save = true;
                        }
                        if flat_btn(ui, "取消", false).clicked() {
                            do_cancel = true;
                        }
                    });
                });
            if do_save {
                let name = self.preset_name_edit.trim().to_string();
                let name = if name.is_empty() { "自定义".to_string() } else { name };
                let mut cols = vec![false; TRACE_COL_COUNT];
                for col in TRACE_COLS {
                    cols[col.idx()] = col.visible(&self.columns);
                }
                self.trace_presets.retain(|p| p.name != name);
                self.trace_presets.push(ColPreset { name: name.clone(), cols });
                self.trace_preset = name;
                self.save_settings();
                self.show_preset_save = false;
            } else if do_cancel || !open {
                self.show_preset_save = false;
            }
        }
        self.trace_window_dialog(ui.ctx());
    }

    fn log_max_rel(&self) -> f64 {
        self.log
            .as_ref()
            .and_then(|l| l.frames.last().map(|f| (f.ts() - l.t0).max(0.0)))
            .unwrap_or(0.0)
    }

    fn open_time_window_dialog(&mut self) {
        let max_rel = self.log_max_rel();
        let (s, e) = self.trace_time_window.unwrap_or((0.0, max_rel));
        self.tw_start_edit = format!("{:.3}", s);
        self.tw_end_edit = format!("{:.3}", e);
        self.tw_threshold_edit = self.trace_auto_window_rows.to_string();
        self.tw_msg.clear();
        self.show_time_window_dialog = true;
    }

    fn show_all_time_window(&mut self) {
        self.trace_time_window = None;
        self.trace_window_auto = false;
        self.trace_window_locked = true;
        self.view_dirty = true;
        self.trace_scroll_offset = 0.0;
        self.tw_msg.clear();
        self.status = "已显示全部日志帧（自动时间窗已暂停，可在「时间窗」中恢复自动）".into();
    }

    fn resume_auto_time_window(&mut self) {
        self.trace_window_locked = false;
        self.trace_window_auto = false;
        self.view_dirty = true;
        self.trace_scroll_offset = 0.0;
        self.tw_msg.clear();
        self.status = "已恢复自动窗口（结果超过阈值时自动限定显示范围）".into();
    }

    fn apply_manual_time_window(&mut self) {
        let parse = |s: &str| -> Option<f64> {
            s.trim()
                .replace(',', "")
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
        };
        let (Some(s0), Some(e0)) = (parse(&self.tw_start_edit), parse(&self.tw_end_edit)) else {
            self.tw_msg = "秒数无效：请输入数字，例如 0 和 270.5".into();
            return;
        };
        if s0 < 0.0 || e0 < s0 {
            self.tw_msg = "时间窗无效：要求 0 ≤ 起始秒 ≤ 结束秒".into();
            return;
        }
        let max_rel = self.log_max_rel();
        let a = s0.clamp(0.0, max_rel);
        let b = e0.clamp(a, max_rel.max(a));
        self.trace_time_window = Some((a, b));
        self.trace_window_auto = false;
        self.trace_window_locked = true;
        self.view_dirty = true;
        self.trace_scroll_offset = 0.0;
        self.tw_msg.clear();
        self.show_time_window_dialog = false;
        self.status = format!("已应用时间窗 {:.3} ~ {:.3} s（仅当前日志临时生效）", a, b);
    }

    fn apply_auto_time_window(&mut self) {
        let raw = self.tw_threshold_edit.trim().replace(',', "");
        let Ok(n) = raw.parse::<usize>() else {
            self.tw_msg = "阈值无效：请输入正整数行数".into();
            return;
        };
        if n == 0 {
            self.tw_msg = "阈值无效：行数必须 ≥ 1".into();
            return;
        }
        let n = n.min(500_000_000);
        self.trace_auto_window_rows = n;
        self.save_settings();
        self.trace_window_locked = false;
        self.view_dirty = true;
        self.trace_scroll_offset = 0.0;
        for st in self.extra_traces.iter_mut().flatten() {
            st.trace_window_locked = false;
            st.view_dirty = true;
            st.trace_scroll_offset = 0.0;
        }
        self.tw_msg.clear();
        self.show_time_window_dialog = false;
        self.status = format!(
            "自动窗口阈值已设为 {} 行（全局设置，下次打开同样生效）",
            fmt_count(n)
        );
    }

    fn trace_window_banner(&mut self, ui: &mut egui::Ui) {
        let Some(log) = &self.log else { return };
        let total = log.frames.len();
        let win = self.trace_time_window;
        let locked_none = win.is_none();
        if locked_none && !self.trace_window_locked {
            return;
        }
        let shown = self.view_rows.len();
        let filter_all = self.filter_all;
        let cand = if filter_all {
            total
        } else {
            self.filtered.len()
        };
        let auto = self.trace_window_auto;
        let mode = self.trace_mode;
        let threshold = self.trace_auto_window_rows;
        let mut do_all = false;
        let mut do_open = false;
        let mut do_resume_auto = false;
        let wide = ui.available_width() >= 900.0;
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if locked_none {
                    if flat_btn(ui, "恢复自动窗口", true)
                        .on_hover_text("解除暂停并恢复自动时间窗（结果超过阈值时自动限定显示范围）")
                        .clicked()
                    {
                        do_resume_auto = true;
                    }
                    if ghost_btn(ui, "设置时间窗…")
                        .on_hover_text("设置时间窗起止秒，或修改自动窗口阈值")
                        .clicked()
                    {
                        do_open = true;
                    }
                } else {
                    if flat_btn(ui, "显示全部", true)
                        .on_hover_text("退出时间窗，显示全部日志帧（本次日志内不再自动限定）")
                        .clicked()
                    {
                        do_all = true;
                    }
                    if ghost_btn(ui, "调整…")
                        .on_hover_text("设置时间窗起止秒，或修改自动窗口阈值")
                        .clicked()
                    {
                        do_open = true;
                    }
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    let (bar, _) = ui.allocate_exact_size(egui::vec2(3.5, 16.0), Sense::hover());
                    ui.painter().rect_filled(bar, 2.0, accent());
                    let title = if locked_none {
                        "已显示全部"
                    } else {
                        match (auto, wide) {
                            (true, true) => "已自动限定时间窗",
                            (true, false) => "自动时间窗",
                            (false, _) => "时间窗",
                        }
                    };
                    let title_resp =
                        ui.label(RichText::new(title).color(accent()).size(12.5).strong());
                    if locked_none {
                        title_resp.on_hover_text(
                            "已显示全部日志帧：时间窗与自动窗口已暂停，可用「恢复自动窗口」或「设置时间窗…」重新限定",
                        );
                    } else {
                        if auto && !wide {
                            title_resp.on_hover_text(
                                "已自动限定时间窗：结果超过阈值时自动限定显示范围",
                            );
                        }
                        if let Some((a, b)) = win {
                            ui.label(
                                RichText::new(format!("{:.3} ~ {:.3} s", a, b))
                                    .color(fg())
                                    .size(12.5),
                            );
                        }
                    }
                    let mut full_info = if locked_none {
                        match mode {
                            DisplayMode::Sequential => format!("显示 {} 帧", fmt_count(shown)),
                            DisplayMode::Fixed => format!("固定格式 {} 个报文", fmt_count(shown)),
                        }
                    } else {
                        match mode {
                            DisplayMode::Sequential => format!("窗口内 {} 帧", fmt_count(shown)),
                            DisplayMode::Fixed => format!("固定格式 {} 个报文", fmt_count(shown)),
                        }
                    };
                    if !filter_all {
                        full_info.push_str(&format!(" / 匹配 {} 帧", fmt_count(cand)));
                    }
                    full_info.push_str(&format!(" / 全部 {} 帧", fmt_count(total)));
                    let mut compact = if locked_none {
                        match mode {
                            DisplayMode::Sequential => format!("显示 {} / ", fmt_count(shown)),
                            DisplayMode::Fixed => format!("固定 {} / ", fmt_count(shown)),
                        }
                    } else {
                        match mode {
                            DisplayMode::Sequential => format!("{} / ", fmt_count(shown)),
                            DisplayMode::Fixed => format!("固定 {} / ", fmt_count(shown)),
                        }
                    };
                    if !filter_all {
                        compact.push_str(&format!("匹配 {} / ", fmt_count(cand)));
                    }
                    compact.push_str(&format!("全部 {}", fmt_count(total)));
                    let mut full_line = full_info;
                    let mut compact_line = compact;
                    if auto {
                        let th = fmt_count(threshold);
                        full_line.push_str(&format!(" · 阈值 {} 行", th));
                        compact_line.push_str(&format!(" / 阈值 {}", th));
                    }
                    let line_w = |s: &str| {
                        ui.painter()
                            .layout_no_wrap(
                                s.to_string(),
                                egui::FontId::proportional(12.0),
                                egui::Color32::PLACEHOLDER,
                            )
                            .size()
                            .x
                    };
                    let avail = ui.available_width();
                    let line = if line_w(&full_line) <= avail {
                        full_line.clone()
                    } else {
                        compact_line
                    };
                    ui.add(
                        egui::Label::new(RichText::new(&line).color(weak()).size(12.0)).truncate(),
                    )
                    .on_hover_text(full_line);
                });
            });
        });
        if do_resume_auto {
            self.resume_auto_time_window();
        } else if do_all {
            self.show_all_time_window();
        } else if do_open {
            self.open_time_window_dialog();
        }
    }

    fn trace_window_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_time_window_dialog {
            return;
        }
        let max_rel = self.log_max_rel();
        let cur_threshold = self.trace_auto_window_rows;
        let mut open = true;
        let mut apply_manual = false;
        let mut show_all = false;
        let mut apply_auto = false;
        let mut close = false;
        egui::Window::new("Trace 时间窗")
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(380.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("时间窗仅当前日志会话内临时生效，不写入工程")
                        .color(weak())
                        .size(12.0),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("起始秒").color(fg()).size(12.5));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tw_start_edit)
                            .desired_width(84.0)
                            .hint_text("0"),
                    );
                    ui.add_space(6.0);
                    ui.label(RichText::new("结束秒").color(fg()).size(12.5));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tw_end_edit)
                            .desired_width(84.0)
                            .hint_text("270.5"),
                    );
                });
                ui.label(
                    RichText::new(format!("日志时间范围：0 ~ {:.3} s", max_rel))
                        .color(weak())
                        .size(11.5),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if flat_btn(ui, "应用时间窗", true).clicked() {
                        apply_manual = true;
                    }
                    if ghost_btn(ui, "显示全部")
                        .on_hover_text("退出时间窗并暂停自动窗口；可用「应用自动窗口」恢复")
                        .clicked()
                    {
                        show_all = true;
                    }
                });
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(2.0);
                ui.label(RichText::new("自动窗口").color(accent()).size(12.5).strong());
                ui.label(
                    RichText::new("打开日志、筛选或清空筛选后，结果超过阈值时自动限定显示行数")
                        .color(weak())
                        .size(11.5),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("阈值").color(fg()).size(12.5));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tw_threshold_edit)
                            .desired_width(96.0)
                            .hint_text("500000"),
                    );
                    ui.label(RichText::new("行").color(weak()).size(12.0));
                    if flat_btn(ui, "应用自动窗口", false).clicked() {
                        apply_auto = true;
                    }
                });
                ui.label(
                    RichText::new(format!(
                        "当前阈值：{} 行（默认 500,000 行）",
                        fmt_count(cur_threshold)
                    ))
                    .color(weak())
                    .size(11.5),
                );
                if !self.tw_msg.is_empty() {
                    ui.add_space(4.0);
                    let msg_col = if self.tw_msg.contains("无效") {
                        err_red()
                    } else {
                        accent()
                    };
                    ui.label(RichText::new(&self.tw_msg).color(msg_col).size(12.0));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ghost_btn(ui, "关闭").clicked() {
                        close = true;
                    }
                });
            });
        if apply_manual {
            self.apply_manual_time_window();
        } else if show_all {
            self.show_all_time_window();
            self.show_time_window_dialog = false;
        } else if apply_auto {
            self.apply_auto_time_window();
        } else if close || !open {
            self.show_time_window_dialog = false;
        }
    }

    fn trace_toolbar(&mut self, ui: &mut egui::Ui) {
        let bus_labels: HashMap<u8, String> = self
            .project
            .buses
            .iter()
            .map(|b| (b.channel, b.name.clone()))
            .collect();
        let mut options: Vec<u8> = self.project.buses.iter().map(|b| b.channel).collect();
        if let Some(log) = &self.log {
            options.extend(log.channel_counts.keys().copied());
        }
        options.sort_unstable();
        options.dedup();

        ui.spacing_mut().item_spacing = egui::vec2(6.0, 5.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 5.0);
            let mut mode_idx = if self.trace_mode == DisplayMode::Sequential {
                0
            } else {
                1
            };
            if segmented(ui, "trace_mode", &["时序", "固定格式"], &mut mode_idx) {
                self.trace_mode = if mode_idx == 0 {
                    DisplayMode::Sequential
                } else {
                    DisplayMode::Fixed
                };
                self.view_dirty = true;
            }
            vsep(ui, 16.0);
            let search_resp = ui.add(
                egui::TextEdit::singleline(&mut self.filter_text_edit)
                    .hint_text("搜索 ID / 报文名 / 数据 / 信号")
                    .desired_width(176.0),
            );
            let search_enter =
                search_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let search_apply = mini_btn(
                ui,
                "应用",
                if self.filter_text_edit != self.filter_text {
                    accent()
                } else {
                    weak()
                },
            )
            .on_hover_text("回车或点击应用搜索条件")
            .clicked();
            if (search_enter || search_apply) && self.filter_text != self.filter_text_edit {
                self.filter_text = self.filter_text_edit.clone();
                self.filter_dirty = true;
            }
            let ch_sel: HashSet<String> = self
                .filter_sel
                .get(&TraceCol::Channel)
                .cloned()
                .unwrap_or_default();
            let sel_text = if ch_sel.is_empty() {
                "全部通道".to_string()
            } else if ch_sel.len() == 1 {
                let one = ch_sel.iter().next().unwrap();
                match one.parse::<u8>() {
                    Ok(ch) => match bus_labels.get(&ch) {
                        Some(n) => format!("CH{ch} {n}"),
                        None => format!("CH{ch}"),
                    },
                    Err(_) => "1 个通道".to_string(),
                }
            } else {
                format!("{} 个通道", ch_sel.len())
            };
            let mut ch_pick: Option<Option<u8>> = None;
            egui::ComboBox::from_id_salt("filter_channel")
                .width(132.0)
                .popup_style(egui::containers::menu::menu_style.into())
                .selected_text(sel_text)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(ch_sel.is_empty(), "全部通道")
                        .clicked()
                    {
                        ch_pick = Some(None);
                    }
                    for ch in &options {
                        let label = match bus_labels.get(ch) {
                            Some(n) => format!("CH{ch} {n}"),
                            None => format!("CH{ch} (未配置总线)"),
                        };
                        if ui
                            .selectable_label(ch_sel.contains(&ch.to_string()), label)
                            .clicked()
                        {
                            ch_pick = Some(Some(*ch));
                        }
                    }
                });
            if let Some(pick) = ch_pick {
                match pick {
                    None => {
                        self.filter_sel.remove(&TraceCol::Channel);
                    }
                    Some(ch) => {
                        let mut set = HashSet::new();
                        set.insert(ch.to_string());
                        self.filter_sel.insert(TraceCol::Channel, set);
                    }
                }
                self.filter_dirty = true;
            }
            const KIND_PRESETS: [(&str, &[&str]); 4] = [
                ("全部类型", &[]),
                ("CAN", &["CAN", "CAN FD", "CAN FD BRS"]),
                ("ETH", &["ETH"]),
                ("错误帧", &["ERR"]),
            ];
            let kind_sel: HashSet<String> = self
                .filter_sel
                .get(&TraceCol::Kind)
                .cloned()
                .unwrap_or_default();
            let kind_idx = KIND_PRESETS.iter().position(|(_, vals)| {
                vals.len() == kind_sel.len() && vals.iter().all(|v| kind_sel.contains(*v))
            });
            let kind_text = match kind_idx {
                Some(i) => KIND_PRESETS[i].0.to_string(),
                None => format!("{} 个类型", kind_sel.len()),
            };
            let mut kind_pick: Option<usize> = None;
            egui::ComboBox::from_id_salt("filter_kind")
                .width(96.0)
                .popup_style(egui::containers::menu::menu_style.into())
                .selected_text(kind_text)
                .show_ui(ui, |ui| {
                    for (i, (name, _)) in KIND_PRESETS.iter().enumerate() {
                        if ui.selectable_label(kind_idx == Some(i), *name).clicked() {
                            kind_pick = Some(i);
                        }
                    }
                });
            if let Some(i) = kind_pick {
                let vals = KIND_PRESETS[i].1;
                if vals.is_empty() {
                    self.filter_sel.remove(&TraceCol::Kind);
                } else {
                    self.filter_sel.insert(
                        TraceCol::Kind,
                        vals.iter().map(|s| s.to_string()).collect(),
                    );
                }
                self.filter_dirty = true;
            }
            const DIR_PRESETS: [(&str, &str); 4] = [
                ("全部方向", ""),
                ("Rx", "Rx"),
                ("Tx", "Tx"),
                ("无方向", "—"),
            ];
            let dir_sel: HashSet<String> = self
                .filter_sel
                .get(&TraceCol::Dir)
                .cloned()
                .unwrap_or_default();
            let dir_idx = DIR_PRESETS.iter().position(|(_, val)| {
                if val.is_empty() {
                    dir_sel.is_empty()
                } else {
                    dir_sel.len() == 1 && dir_sel.contains(*val)
                }
            });
            let dir_text = match dir_idx {
                Some(i) => DIR_PRESETS[i].0.to_string(),
                None => format!("{} 个方向", dir_sel.len()),
            };
            let mut dir_pick: Option<usize> = None;
            egui::ComboBox::from_id_salt("filter_dir")
                .width(88.0)
                .popup_style(egui::containers::menu::menu_style.into())
                .selected_text(dir_text)
                .show_ui(ui, |ui| {
                    for (i, (name, _)) in DIR_PRESETS.iter().enumerate() {
                        if ui.selectable_label(dir_idx == Some(i), *name).clicked() {
                            dir_pick = Some(i);
                        }
                    }
                });
            if let Some(i) = dir_pick {
                let val = DIR_PRESETS[i].1;
                if val.is_empty() {
                    self.filter_sel.remove(&TraceCol::Dir);
                } else {
                    let mut set = HashSet::new();
                    set.insert(val.to_string());
                    self.filter_sel.insert(TraceCol::Dir, set);
                }
                self.filter_dirty = true;
            }
            if ghost_btn(ui, "清除筛选").clicked() {
                let had_filter = !self.filter_text.trim().is_empty()
                    || !self.filter_id.trim().is_empty()
                    || !self.filter_name.trim().is_empty()
                    || !self.filter_len.trim().is_empty()
                    || !self.filter_data.trim().is_empty()
                    || !self.filter_time.trim().is_empty()
                    || !self.filter_info.trim().is_empty()
                    || self.filter_sel.values().any(|s| !s.is_empty())
                    || self.filter_col_q.values().any(|q| !q.trim().is_empty());
                self.filter_text.clear();
                self.filter_text_edit.clear();
                self.filter_id.clear();
                self.filter_name.clear();
                self.filter_len.clear();
                self.filter_data.clear();
                self.filter_time.clear();
                self.filter_info.clear();
                self.filter_sel.clear();
                self.filter_col_q.clear();
                self.trace_col_popup = None;
                self.filter_dirty = true;
                if had_filter {
                    self.trace_window_locked = false;
                }
            }
            vsep(ui, 16.0);
            let tw_hover = match self.trace_time_window {
                Some((a, b)) => format!("时间窗 {:.3} ~ {:.3} s（点击调整）", a, b),
                None if self.trace_window_locked => {
                    "已显示全部日志帧（点击设置时间窗或恢复自动窗口）".to_string()
                }
                None => "设置 Trace 显示时间窗（仅当前日志临时生效）".to_string(),
            };
            let tw_active = self.trace_time_window.is_some() || self.trace_window_locked;
            if mini_btn(ui, "时间窗", if tw_active { accent() } else { weak() })
            .on_hover_text(tw_hover)
            .clicked()
            {
                self.open_time_window_dialog();
            }
            vsep(ui, 16.0);
            {
                let presets = self.all_col_presets();
                let mut picked: Option<ColPreset> = None;
                let mut want_save = false;
                let mut want_delete = false;
                let preset_resp = egui::ComboBox::from_id_salt("col_preset")
                    .width(116.0)
                    .popup_style(egui::containers::menu::menu_style.into())
                    .selected_text(self.trace_preset.clone())
                    .show_ui(ui, |ui| {
                        for pr in &presets {
                            if ui
                                .selectable_label(
                                    self.trace_preset == pr.name,
                                    &pr.name,
                                )
                                .clicked()
                            {
                                picked = Some(pr.clone());
                            }
                        }
                        ui.separator();
                        if ui.button("保存当前为配置…").clicked() {
                            want_save = true;
                            ui.close();
                        }
                        let is_builtin = builtin_col_presets()
                            .iter()
                            .any(|p| p.name == self.trace_preset);
                        if !is_builtin
                            && self.trace_presets.iter().any(|p| p.name == self.trace_preset)
                            && ui.button("删除当前配置").clicked()
                        {
                            want_delete = true;
                            ui.close();
                        }
                    });
                preset_resp
                    .response
                    .on_hover_text("列配置：Trace 列显示预设");
                if let Some(pr) = picked {
                    self.apply_col_preset(&pr);
                }
                if want_save {
                    self.preset_name_edit = self.trace_preset.clone();
                    self.show_preset_save = true;
                }
                if want_delete {
                    let name = self.trace_preset.clone();
                    self.trace_presets.retain(|p| p.name != name);
                    self.trace_preset = "自定义".into();
                    self.save_settings();
                }
            }
            top_menu_resp(ui, "字段 ▼", |ui| {
                let mut changed = false;
                for col in TRACE_COLS {
                    let mut on = col.visible(&self.columns);
                    if ui.checkbox(&mut on, col.title()).changed() {
                        col.set_visible(&mut self.columns, on);
                        changed = true;
                    }
                }
                if changed {
                    self.trace_preset = "自定义".into();
                    self.save_settings();
                }
                ui.separator();
                if ui.button("显示全部").clicked() {
                    for col in TRACE_COLS {
                        col.set_visible(&mut self.columns, true);
                    }
                    self.trace_preset = "自定义".into();
                    self.save_settings();
                    ui.close();
                }
                if ui.button("恢复默认").clicked() {
                    self.columns = TraceColumns::default();
                    self.trace_preset = "CAN 默认".into();
                    self.save_settings();
                    ui.close();
                }
            })
            .on_hover_text("字段选择器：勾选 Trace 中显示的列");
            vsep(ui, 16.0);
            let shown = self.view_rows.len();
            let total = self.log.as_ref().map(|l| l.frames.len()).unwrap_or(0);
            let in_window = self.trace_time_window.is_some();
            let (txt, col) = match self.trace_mode {
                DisplayMode::Sequential => {
                    let t = if in_window {
                        format!(
                            "窗口内 {} / 全部 {} 帧",
                            fmt_count(shown),
                            fmt_count(total)
                        )
                    } else {
                        format!("{}/{} 帧", fmt_count(shown), fmt_count(total))
                    };
                    let c = if shown < total { accent() } else { weak() };
                    (t, c)
                }
                DisplayMode::Fixed => (
                    if in_window {
                        format!(
                            "固定格式 {} 个报文 · 窗口内 · 全部 {} 帧",
                            fmt_count(shown),
                            fmt_count(total)
                        )
                    } else {
                        format!(
                            "固定格式 {} 个报文 · 日志 {} 帧",
                            fmt_count(shown),
                            fmt_count(total)
                        )
                    },
                    weak(),
                ),
            };
            ui.label(RichText::new(txt).color(col).size(12.5))
                .on_hover_text("当前显示的帧数 / 日志总帧数（时间窗与筛选后的可见范围）");
            vsep(ui, 16.0);
            ui.label(RichText::new("排序").color(weak()).size(12.5))
                .on_hover_text("点击表头排序 · 拖边界调列宽 · ✓点开信号");
            match self.trace_sort {
                Some((scol, asc)) => {
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            self.col_title(scol),
                            if asc { "▲" } else { "▼" }
                        ))
                        .color(accent())
                        .size(12.5),
                    );
                    if mini_btn(ui, "取消排序", accent())
                        .on_hover_text("取消排序，恢复日志原始顺序")
                        .clicked()
                    {
                        self.trace_sort = None;
                        self.view_dirty = true;
                    }
                }
                None => {
                    ui.label(
                        RichText::new("原始顺序（未排序）")
                            .color(weak())
                            .size(12.5),
                    );
                }
            }
            vsep(ui, 16.0);
            let mut tf = self.time_format;
            let tf_resp = egui::ComboBox::from_id_salt("time_format")
                .width(118.0)
                .popup_style(egui::containers::menu::menu_style.into())
                .selected_text(tf.label())
                .show_ui(ui, |ui| {
                    for opt in [TimeFormat::Relative, TimeFormat::Absolute] {
                        ui.selectable_value(&mut tf, opt, opt.label());
                    }
                });
            tf_resp.response.on_hover_text("时间格式");
            if tf != self.time_format {
                self.time_format = tf;
                self.save_settings();
            }
            vsep(ui, 16.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.jump_time)
                    .hint_text("跳转秒")
                    .desired_width(66.0),
            );
            if ghost_btn(ui, "跳转")
                .on_hover_text("定位到指定时间（相对日志起点，单位秒）")
                .clicked()
            {
                self.do_jump();
            }
            if ghost_btn(ui, "首帧")
                .on_hover_text("定位到日志首帧（在时间窗外时自动平移时间窗）")
                .clicked()
            {
                self.jump_edge(false);
            }
            if ghost_btn(ui, "末帧")
                .on_hover_text("定位到日志末帧（在时间窗外时自动平移时间窗）")
                .clicked()
            {
                self.jump_edge(true);
            }
            if ghost_btn(ui, "导出 CSV")
                .on_hover_text("把当前筛选/排序/时间窗内的所有行导出为 CSV")
                .clicked()
            {
                self.export_trace_csv();
            }
            if self.trace_mode == DisplayMode::Fixed {
                vsep(ui, 16.0);
                ui.label(
                    RichText::new("固定格式：相同 CH+ID 只显示最新一帧")
                        .color(weak())
                        .size(12.0),
                );
            }
        });
    }

    fn trace_table(&mut self, ui: &mut egui::Ui) {
        let cols: Vec<(usize, TraceCol)> = TRACE_COLS
            .iter()
            .enumerate()
            .filter(|(_, c)| c.visible(&self.columns))
            .map(|(i, c)| (i, *c))
            .collect();
        if cols.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.label(
                    RichText::new("未显示任何字段：点击上方「字段 ▼」勾选要显示的列").color(weak()),
                );
            });
            return;
        }
        let Some(log) = &self.log else { return };
        // Zero the row gap so show_rows' virtual pitch equals TRACE_ROW_H
        // (otherwise show_rows reads the themed item_spacing and jump/scroll drift).
        ui.spacing_mut().item_spacing.y = 0.0;
        let full_w = (ui.available_width() - 10.0).max(240.0);
        let expand_w = 20.0f32;
        let avail_w = (full_w - expand_w).max(200.0);
        let mut widths = self.trace_widths;
        if self.time_format == TimeFormat::Absolute {
            let ti = TraceCol::Time.idx();
            widths[ti] = widths[ti].max(196.0);
        }
        let stored_sum: f32 = cols
            .iter()
            .map(|(i, _)| widths[*i].max(24.0))
            .sum::<f32>()
            .max(1.0);
        let unit = stored_sum / avail_w;
        let mut rel: Vec<(f32, f32)> = Vec::with_capacity(cols.len());
        let mut acc = 0.0f32;
        for (k, (i, _)) in cols.iter().enumerate() {
            let w = if k + 1 == cols.len() {
                (avail_w - acc).max(24.0)
            } else {
                (widths[*i].max(24.0) / unit).max(24.0)
            };
            rel.push((acc, w));
            acc += w;
        }
        if self.time_format == TimeFormat::Absolute && cols.len() > 1 {
            let ti = TraceCol::Time.idx();
            if let Some(k) = cols.iter().position(|(i, _)| *i == ti) {
                let cap = (avail_w - 24.0 * (cols.len() - 1) as f32).max(196.0);
                let need = (avail_w * 0.30).clamp(196.0, cap);
                if rel[k].1 < need {
                    let others: f32 = rel
                        .iter()
                        .enumerate()
                        .filter(|(j, _)| *j != k)
                        .map(|(_, (_, w))| *w)
                        .sum();
                    let remain = (avail_w - need).max(0.0);
                    let f = if others > 0.0 { remain / others } else { 0.0 };
                    for (j, (_, w)) in rel.iter_mut().enumerate() {
                        *w = if j == k { need } else { (*w * f).max(24.0) };
                    }
                    let mut acc2 = 0.0f32;
                    let ncols = rel.len();
                    for (j, (x, w)) in rel.iter_mut().enumerate() {
                        *x = acc2;
                        if j + 1 == ncols {
                            *w = (avail_w - acc2).max(24.0);
                        }
                        acc2 += *w;
                    }
                }
            }
        }

        let mut new_sel: Option<usize> = None;
        let mut new_sort: Option<Option<(TraceCol, bool)>> = None;
        let mut new_widths: Option<[f32; TRACE_COL_COUNT]> = None;
        let mut copy_text: Option<String> = None;
        let mut new_popup: Option<Option<TraceFilterPopup>> = None;
        let jump = self.jump_row.take();
        let selected = self.selected_row;
        let sort_state = self.trace_sort;
        let view_rows = &self.view_rows;
        let t0 = log.t0;
        let base_unix = log.base_unix;

        let (hdr_rect, _) =
            ui.allocate_exact_size(egui::vec2(full_w, TRACE_HDR_H), Sense::hover());
        {
            let p = ui.painter_at(hdr_rect);
            p.rect_filled(hdr_rect, 0.0, card_bg());
            p.line_segment(
                [
                    egui::pos2(hdr_rect.left(), hdr_rect.bottom() - 0.5),
                    egui::pos2(hdr_rect.right(), hdr_rect.bottom() - 0.5),
                ],
                Stroke::new(1.0, border()),
            );
            let mut widths_edit = self.trace_widths;
            let min_stored = 30.0 * unit;
            let mut resized = false;
            p.text(
                egui::pos2(hdr_rect.left() + 2.0, hdr_rect.center().y),
                egui::Align2::CENTER_CENTER,
                "＋",
                FontId::proportional(10.0),
                weak(),
            );
            for (k, (ci, col)) in cols.iter().enumerate() {
                let (xo, w) = rel[k];
                let cell = egui::Rect::from_min_size(
                    egui::pos2(hdr_rect.left() + expand_w + xo, hdr_rect.top()),
                    egui::vec2(w, TRACE_HDR_H),
                );
                if k > 0 {
                    p.line_segment(
                        [
                            egui::pos2(cell.left(), cell.top() + 6.0),
                            egui::pos2(cell.left(), cell.bottom() - 6.0),
                        ],
                        Stroke::new(1.0, border()),
                    );
                }
                let active = sort_state.map(|s| s.0 == *col).unwrap_or(false);
                let sort_asc = sort_state.map(|s| s.1).unwrap_or(true);
                let sortable = true;
                let filterable = true;
                let flt_on = filterable && self.col_filter_active(*col);
                let title = if active {
                    format!("{} {}", self.col_title(*col), if sort_asc { "▲" } else { "▼" })
                } else {
                    self.col_title(*col).to_string()
                };
                let tcol = if active {
                    accent()
                } else {
                    pal().header_text
                };
                let pad_l = if k == 0 { 11.0 } else { 7.0 };
                let glyph_w = if filterable { 20.0 } else { 0.0 };
                let g = p.layout_no_wrap(title, FontId::proportional(12.0), tcol);
                let gy = cell.center().y - g.size().y * 0.5;
                let clip = p.with_clip_rect(egui::Rect::from_min_max(
                    egui::pos2(cell.left(), cell.top()),
                    egui::pos2(cell.right() - glyph_w - 2.0, cell.bottom()),
                ));
                clip.galley(egui::pos2(cell.left() + pad_l, gy), g, tcol);
                if sortable {
                    let click_rect = egui::Rect::from_min_size(
                        cell.min,
                        egui::vec2((w - 5.0 - glyph_w).max(4.0), TRACE_HDR_H),
                    );
                    let r = ui
                        .interact(
                            click_rect,
                            ui.scope_id().with(("trace_hdr_sort", k)),
                            Sense::click(),
                        )
                        .on_hover_text("点击排序：升序 → 降序 → 取消");
                    if r.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if r.clicked() {
                        new_sort = Some(if active {
                            if sort_asc {
                                Some((*col, false))
                            } else {
                                None
                            }
                        } else {
                            Some((*col, true))
                        });
                    }
                }
                if filterable {
                    let fr = egui::Rect::from_center_size(
                        egui::pos2(cell.right() - 13.0, cell.center().y),
                        egui::vec2(16.0, 18.0),
                    );
                    let popup_open =
                        matches!(self.trace_col_popup.as_ref(), Some(p) if p.col == *col);
                    let fg = if popup_open || flt_on {
                        accent()
                    } else {
                        weak()
                    };
                    let fcx = fr.center().x;
                    let fcy = fr.center().y;
                    let sw = Stroke::new(1.5, fg);
                    p.line_segment(
                        [
                            egui::pos2(fcx - 5.0, fcy - 5.0),
                            egui::pos2(fcx + 5.0, fcy - 5.0),
                        ],
                        sw,
                    );
                    p.line_segment(
                        [
                            egui::pos2(fcx - 5.0, fcy - 5.0),
                            egui::pos2(fcx - 1.0, fcy + 1.0),
                        ],
                        sw,
                    );
                    p.line_segment(
                        [
                            egui::pos2(fcx + 5.0, fcy - 5.0),
                            egui::pos2(fcx + 1.0, fcy + 1.0),
                        ],
                        sw,
                    );
                    p.line_segment(
                        [
                            egui::pos2(fcx - 1.0, fcy + 1.0),
                            egui::pos2(fcx + 1.0, fcy + 1.0),
                        ],
                        sw,
                    );
                    p.line_segment(
                        [
                            egui::pos2(fcx, fcy + 1.0),
                            egui::pos2(fcx, fcy + 6.0),
                        ],
                        sw,
                    );
                    if flt_on {
                        p.circle_filled(egui::pos2(fcx + 6.0, fcy - 5.0), 2.0, accent());
                    }
                    let r = ui
                        .interact(fr, ui.scope_id().with(("trace_hdr_filter", k)), Sense::click())
                        .on_hover_text("按该列筛选");
                    if r.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if r.clicked() {
                        if popup_open {
                            new_popup = Some(None);
                        } else {
                            new_popup = Some(Some(TraceFilterPopup {
                                col: *col,
                                pos: egui::pos2(fr.left() - 8.0, fr.bottom() + 6.0),
                                draft_q: self.applied_col_query(*col),
                                draft_sel: self
                                    .filter_sel
                                    .get(col)
                                    .cloned()
                                    .unwrap_or_default(),
                            }));
                        }
                    }
                }
                if k + 1 < cols.len() {
                    let hr = egui::Rect::from_min_max(
                        egui::pos2(cell.right() - 4.0, cell.top()),
                        egui::pos2(cell.right() + 3.0, cell.bottom()),
                    );
                    let r = ui.interact(hr, ui.scope_id().with(("trace_hdr_resize", k)), Sense::drag());
                    if r.hovered() || r.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                    }
                    if r.dragged() {
                        let dx = r.drag_delta().x;
                        if dx != 0.0 {
                            let dw = dx * unit;
                            let ci2 = cols[k + 1].0;
                            widths_edit[*ci] = (widths_edit[*ci] + dw).max(min_stored);
                            widths_edit[ci2] = (widths_edit[ci2] - dw).max(min_stored);
                            resized = true;
                        }
                    }
                }
            }
            if resized {
                new_widths = Some(widths_edit);
            }
        }

        let total_h = self.total_trace_height();
        let extra_at_row = |pos: usize| -> f32 { self.expanded_extra_at(pos) };
        let row_y_of = |pos: usize| -> f64 { self.row_y(pos) };
        let mut toggle_expand: Option<usize> = None;
        let mut paint_rows = |ui: &mut egui::Ui,
                              content_left: f32,
                              content_top: f32,
                              origin_y: f64,
                              range_top: f64,
                              range_bot: f64| {
            let local_top = range_top.max(0.0);
            let local_bot = range_bot.min(total_h);
            let n = view_rows.len();
            let mut lo = 0usize;
            let mut hi = n;
            while lo < hi {
                let mid = (lo + hi) / 2;
                let bottom =
                    row_y_of(mid) + TRACE_ROW_H as f64 + extra_at_row(mid) as f64;
                if bottom <= local_top {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            let mut r = lo;
            while r < n {
                let ry = row_y_of(r);
                if ry >= local_bot {
                    break;
                }
                let idx = view_rows[r];
                let frame = &log.frames[idx];
                let rect = egui::Rect::from_min_size(
                    egui::pos2(content_left, content_top + (ry - origin_y) as f32),
                    egui::vec2(full_w, TRACE_ROW_H),
                );
                let resp = ui.interact(rect, ui.id().with(("trace_row", r)), Sense::click());
                let is_sel = selected == Some(idx);
                let row_bg = if is_sel {
                    row_sel()
                } else if resp.hovered() {
                    row_hover()
                } else if r % 2 == 1 {
                    row_odd()
                } else {
                    bg()
                };
                let p = ui.painter_at(rect);
                if row_bg != bg() {
                    p.rect_filled(rect, 0.0, row_bg);
                }
                let chc = channel_color(frame.channel());
                p.rect_filled(
                    egui::Rect::from_min_size(rect.min, egui::vec2(3.0, TRACE_ROW_H)),
                    0.0,
                    chc,
                );
                if is_sel {
                    p.rect_filled(
                        egui::Rect::from_min_size(
                            egui::pos2(rect.left() + 3.0, rect.top()),
                            egui::vec2(2.0, TRACE_ROW_H),
                        ),
                        0.0,
                        accent(),
                    );
                }
                let expanded = self.trace_expanded.contains(&idx);
                let er = egui::Rect::from_center_size(
                    egui::pos2(rect.left() + 11.0, rect.center().y),
                    egui::vec2(15.0, 16.0),
                );
                let btn = ui
                    .interact(er, ui.id().with(("trace_exp", r)), Sense::click())
                    .on_hover_text(if expanded { "收起信号" } else { "展开信号解析" });
                let ex_color = if btn.hovered() || expanded {
                    accent()
                } else {
                    weak()
                };
                p.text(
                    er.center(),
                    egui::Align2::CENTER_CENTER,
                    if expanded { "−" } else { "+" },
                    FontId::proportional(14.0),
                    ex_color,
                );
                if btn.clicked() {
                    toggle_expand = Some(idx);
                }
                let eth_info = match frame {
                    Frame::Eth(e) => Some(log::pcap::parse_eth(&e.bytes)),
                    _ => None,
                };
                for (k, (_, col)) in cols.iter().enumerate() {
                    let (xo, w) = rel[k];
                    let pad_l = if k == 0 { 11.0 } else { 7.0 };
                    let cell = egui::Rect::from_min_max(
                        egui::pos2(rect.left() + expand_w + xo + pad_l, rect.top() + 1.0),
                        egui::pos2(rect.left() + expand_w + xo + w - 4.0, rect.bottom() - 1.0),
                    );
                    if cell.width() <= 2.0 {
                        continue;
                    }
                    let text = self.cell_text_cached(
                        idx,
                        frame,
                        eth_info.as_ref(),
                        t0,
                        base_unix,
                        *col,
                    );
                    let (font, color) = cell_style(frame, *col, &text);
                    paint_fit(&p, cell, &text, font, color);
                }
                let on_btn = ui
                    .ctx()
                    .pointer_interact_pos()
                    .map(|q| er.contains(q))
                    .unwrap_or(false);
                if resp.clicked() && !on_btn {
                    new_sel = Some(idx);
                }
                resp.context_menu(|ui| {
                    if ui.button("复制数据 (hex)").clicked() {
                        copy_text = Some(frame_data_hex(frame));
                        ui.close();
                    }
                    if ui.button("复制 ID").clicked() {
                        copy_text = Some(match frame {
                            Frame::Can(f) => {
                                if f.extended {
                                    format!("{:08X}", f.id)
                                } else {
                                    format!("{:03X}", f.id)
                                }
                            }
                            _ => String::new(),
                        });
                        ui.close();
                    }
                });
                let extra = extra_at_row(r);
                if extra > 0.0 {
                    let dr = egui::Rect::from_min_size(
                        egui::pos2(rect.left(), rect.bottom()),
                        egui::vec2(full_w, extra),
                    );
                    let dp = ui.painter_at(dr);
                    dp.rect_filled(dr, 0.0, pal().detail_bg);
                    dp.line_segment(
                        [
                            egui::pos2(dr.left(), dr.top()),
                            egui::pos2(dr.right(), dr.top()),
                        ],
                        Stroke::new(1.0, border()),
                    );
                    dp.line_segment(
                        [
                            egui::pos2(dr.left(), dr.bottom() - 0.5),
                            egui::pos2(dr.right(), dr.bottom() - 0.5),
                        ],
                        Stroke::new(1.0, border()),
                    );
                    let x0 = dr.left() + expand_w + 10.0;
                    let inner_w = (dr.right() - x0 - 8.0).max(120.0);
                    let mut y = dr.top() + 5.0;
                    let line_h = 18.0;
                    match frame {
                        Frame::Can(f) => match self.decode_frame(f) {
                            Some((msg, decoded)) => {
                                paint_ellipsis(
                                    &dp,
                                    egui::Rect::from_min_size(
                                        egui::pos2(x0, y),
                                        egui::vec2(inner_w, 16.0),
                                    ),
                                    &format!(
                                        "{:03X} {}   DLC {}   信号 {} 个",
                                        f.id, msg.name, f.data.len(), decoded.len()
                                    ),
                                    FontId::proportional(11.5),
                                    accent(),
                                );
                                y += line_h;
                                let w_sig = (inner_w * 0.25).max(130.0);
                                let w_raw = (inner_w * 0.07).max(46.0);
                                let w_phys = (inner_w * 0.27).max(150.0);
                                let w_unit = (inner_w * 0.09).max(50.0);
                                let w_enum = (inner_w * 0.14).max(80.0);
                                let xs = [
                                    0.0,
                                    w_sig,
                                    w_sig + w_raw,
                                    w_sig + w_raw + w_phys,
                                    w_sig + w_raw + w_phys + w_unit,
                                    w_sig + w_raw + w_phys + w_unit + w_enum,
                                ];
                                let ws = [
                                    w_sig,
                                    w_raw,
                                    w_phys,
                                    w_unit,
                                    w_enum,
                                    (inner_w - xs[5]).max(60.0),
                                ];
                                for (hi2, h) in
                                    ["信号", "原始值", "物理值", "单位", "值表", "备注"]
                                        .iter()
                                        .enumerate()
                                {
                                    paint_ellipsis(
                                        &dp,
                                        egui::Rect::from_min_size(
                                            egui::pos2(x0 + xs[hi2], y),
                                            egui::vec2(ws[hi2] - 6.0, 16.0),
                                        ),
                                        h,
                                        FontId::proportional(11.0),
                                        weak(),
                                    );
                                }
                                y += line_h;
                                for d in decoded.iter().take(60) {
                                    let raw_s = format!("{}", d.raw);
                                    let val = match &d.text {
                                        Some(t) => format!("{} ({})", d.value, t),
                                        None => format!("{}", d.value),
                                    };
                                    let cells: [(&str, FontId, Color32); 6] = [
                                        (
                                            d.name.as_str(),
                                            FontId::monospace(11.5),
                                            pal().signal_name,
                                        ),
                                        (raw_s.as_str(), FontId::monospace(11.5), fg()),
                                        (val.as_str(), FontId::monospace(11.5), fg()),
                                        (d.unit.as_str(), FontId::proportional(11.5), dim()),
                                        (
                                            d.text.as_deref().unwrap_or(""),
                                            FontId::proportional(11.5),
                                            ok_green(),
                                        ),
                                        (d.comment.as_str(), FontId::proportional(11.5), dim()),
                                    ];
                                    for (ci2, (txt, font, color)) in cells.into_iter().enumerate() {
                                        paint_ellipsis(
                                            &dp,
                                            egui::Rect::from_min_size(
                                                egui::pos2(x0 + xs[ci2], y),
                                                egui::vec2(ws[ci2] - 6.0, 16.0),
                                            ),
                                            txt,
                                            font,
                                            color,
                                        );
                                    }
                                    y += line_h;
                                }
                                if decoded.len() > 60 {
                                    paint_ellipsis(
                                        &dp,
                                        egui::Rect::from_min_size(
                                            egui::pos2(x0, y),
                                            egui::vec2(inner_w, 16.0),
                                        ),
                                        &format!("… 还有 {} 个信号", decoded.len() - 60),
                                        FontId::proportional(11.5),
                                        weak(),
                                    );
                                }
                                if decoded.is_empty() {
                                    paint_ellipsis(
                                        &dp,
                                        egui::Rect::from_min_size(
                                            egui::pos2(x0, y),
                                            egui::vec2(inner_w, 16.0),
                                        ),
                                        "该报文没有定义信号",
                                        FontId::proportional(11.5),
                                        weak(),
                                    );
                                }
                            }
                            None => {
                                paint_ellipsis(
                                    &dp,
                                    egui::Rect::from_min_size(
                                        egui::pos2(x0, y),
                                        egui::vec2(inner_w, 16.0),
                                    ),
                                    "当前通道未绑定 DBC 或该 ID 未定义，无法解析信号",
                                    FontId::proportional(11.5),
                                    weak(),
                                );
                            }
                        },
                        Frame::Eth(e) => {
                            let info = log::pcap::parse_eth(&e.bytes);
                            let dash = |s: &str| {
                                if s.is_empty() {
                                    "—".to_string()
                                } else {
                                    s.to_string()
                                }
                            };
                            let lines: [String; 7] = [
                                format!(
                                    "ETH  {} → {}   长度 {} 字节",
                                    dash(&info.src_mac),
                                    dash(&info.dst_mac),
                                    e.bytes.len()
                                ),
                                format!(
                                    "VLAN {}   EtherType {} (0x{:04X})   协议 {} / {}",
                                    info.vlan
                                        .map(|v| v.to_string())
                                        .unwrap_or_else(|| "—".into()),
                                    info.ethertype_name,
                                    info.ethertype,
                                    dash(&info.protocol),
                                    dash(&info.app_name)
                                ),
                                format!(
                                    "源IP {}   目的IP {}",
                                    dash(&info.src_ip),
                                    dash(&info.dst_ip)
                                ),
                                format!(
                                    "源端口 {}   目的端口 {}",
                                    info.src_port
                                        .map(|p| p.to_string())
                                        .unwrap_or_else(|| "—".into()),
                                    info.dst_port
                                        .map(|p| p.to_string())
                                        .unwrap_or_else(|| "—".into())
                                ),
                                format!("摘要：{}", info.summary),
                                format!("原始数据：{}", hex_preview(&e.bytes, 48)),
                                String::new(),
                            ];
                            for (li, ln) in lines.iter().enumerate() {
                                if li == 6 {
                                    break;
                                }
                                paint_ellipsis(
                                    &dp,
                                    egui::Rect::from_min_size(
                                        egui::pos2(x0, y + li as f32 * line_h),
                                        egui::vec2(inner_w, 16.0),
                                    ),
                                    ln,
                                    FontId::proportional(11.5),
                                    if li == 0 {
                                        pal().eth_text
                                    } else if li >= 4 {
                                        pal().info_text
                                    } else {
                                        fg()
                                    },
                                );
                            }
                        }
                        Frame::Error(e) => {
                            paint_ellipsis(
                                &dp,
                                egui::Rect::from_min_size(
                                    egui::pos2(x0, y),
                                    egui::vec2(inner_w, 16.0),
                                ),
                                &e.text,
                                FontId::proportional(11.5),
                                warn(),
                            );
                        }
                    }
                }
                r += 1;
            }
        };
        let mut pending_scroll: Option<f64> = None;
        if total_h <= TRACE_VIRTUAL_HEIGHT_THRESHOLD {
            let target = if let Some(j) = jump {
                let j = j.min(view_rows.len().saturating_sub(1));
                row_y_of(j) as f32
            } else {
                self.trace_scroll_offset as f32
            };
            let body_out = egui::ScrollArea::vertical()
                .id_salt("trace_body")
                .auto_shrink([false, false])
                .vertical_scroll_offset(target)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let (content_rect, _) = ui.allocate_exact_size(
                        egui::vec2(full_w, total_h.max(1.0) as f32),
                        Sense::hover(),
                    );
                    let clip = ui.clip_rect();
                    let local_top = (clip.top() - content_rect.top()) as f64;
                    let local_bot = (clip.bottom() - content_rect.top()) as f64;
                    paint_rows(
                        ui,
                        content_rect.left(),
                        content_rect.top(),
                        0.0,
                        local_top,
                        local_bot,
                    );
                });
            pending_scroll = Some(body_out.state.clamped_offset().y as f64);
        } else {
            let avail_w = ui.available_width();
            let avail_h = ui.available_height().max(1.0);
            let (viewport_rect, _) =
                ui.allocate_exact_size(egui::vec2(avail_w, avail_h), Sense::hover());
            let max_offset = (total_h - avail_h as f64).max(0.0);
            let mut offset = if let Some(j) = jump {
                let j = j.min(view_rows.len().saturating_sub(1));
                row_y_of(j)
            } else {
                self.trace_scroll_offset
            }
            .clamp(0.0, max_offset);
            if ui.rect_contains_pointer(viewport_rect) {
                let dy = ui.input(|i| i.smooth_scroll_delta.y);
                if dy != 0.0 {
                    offset = (offset - dy as f64).clamp(0.0, max_offset);
                    ui.input_mut(|i| i.smooth_scroll_delta.y = 0.0);
                }
            }
            let track = egui::Rect::from_min_max(
                egui::pos2(viewport_rect.right() - 7.0, viewport_rect.top() + 2.0),
                egui::pos2(viewport_rect.right() - 1.0, viewport_rect.bottom() - 2.0),
            );
            let track_h = track.height().max(1.0) as f64;
            let thumb_h = ((avail_h as f64 / total_h.max(1.0)) * track_h)
                .clamp(28.0_f64.min(track_h), track_h) as f32;
            let travel = (track_h - thumb_h as f64).max(0.0);
            let thumb_rect_at = |off: f64| {
                let frac = if max_offset > 0.0 {
                    (off / max_offset).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                egui::Rect::from_min_size(
                    egui::pos2(track.left(), track.top() + (frac * travel) as f32),
                    egui::vec2(track.width(), thumb_h),
                )
            };
            let thumb_rect = thumb_rect_at(offset);
            let track_resp = ui.interact(
                track,
                ui.id().with("trace_vscroll_track"),
                Sense::click(),
            );
            let thumb_resp = ui.interact(
                thumb_rect,
                ui.id().with("trace_vscroll_thumb"),
                Sense::click_and_drag(),
            );
            if thumb_resp.dragged() && travel > 0.0 {
                let dy = thumb_resp.drag_delta().y as f64;
                offset = (offset + dy * max_offset / travel).clamp(0.0, max_offset);
            }
            if track_resp.clicked() {
                if let Some(p) = ui.ctx().pointer_interact_pos() {
                    if !thumb_rect.contains(p) {
                        let local_y = (p.y - track.top()) as f64;
                        let f = ((local_y - thumb_h as f64 * 0.5) / travel).clamp(0.0, 1.0);
                        offset = (f * max_offset).clamp(0.0, max_offset);
                    }
                }
            }
            if thumb_resp.hovered() || thumb_resp.dragged() {
                ui.ctx().set_cursor_icon(if thumb_resp.dragged() {
                    egui::CursorIcon::Grabbing
                } else {
                    egui::CursorIcon::PointingHand
                });
            }
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(viewport_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            child.set_clip_rect(viewport_rect.intersect(ui.clip_rect()));
            paint_rows(
                &mut child,
                viewport_rect.left(),
                viewport_rect.top(),
                offset,
                offset,
                offset + avail_h as f64,
            );
            let final_thumb = thumb_rect_at(offset);
            let hovered = thumb_resp.hovered() || thumb_resp.dragged() || track_resp.hovered();
            let sp = ui.painter_at(viewport_rect);
            sp.rect_filled(track, 3.0, pal().detail_bg);
            let thumb_color = if thumb_resp.dragged() {
                accent()
            } else if hovered {
                dim()
            } else {
                weak()
            };
            sp.rect_filled(final_thumb, 3.0, thumb_color);
            pending_scroll = Some(offset);
        }
        if let Some(off) = pending_scroll {
            self.trace_scroll_offset = off;
        }
        if let Some(idx) = toggle_expand {
            if !self.trace_expanded.remove(&idx) {
                self.trace_expanded.insert(idx);
            }
            self.rebuild_expanded_view();
        }
        if let Some(idx) = new_sel {
            self.selected_row = Some(idx);
        }
        if let Some(s) = new_sort {
            self.trace_sort = s;
            self.view_dirty = true;
        }
        if let Some(w) = new_widths {
            self.trace_widths = w;
        }
        if let Some(t) = copy_text {
            ui.ctx().copy_text(t);
        }
        if let Some(state) = new_popup {
            self.trace_col_popup = state;
        }
        let ctx = ui.ctx().clone();
        self.trace_filter_popup(&ctx, hdr_rect);
    }

    fn col_filter_active(&self, col: TraceCol) -> bool {
        if self
            .filter_sel
            .get(&col)
            .map(|s| !s.is_empty())
            .unwrap_or(false)
        {
            return true;
        }
        if self
            .filter_col_q
            .get(&col)
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
        {
            return true;
        }
        match col {
            TraceCol::Time => !self.filter_time.trim().is_empty(),
            TraceCol::Id => !self.filter_id.trim().is_empty(),
            TraceCol::Name => !self.filter_name.trim().is_empty(),
            TraceCol::Len => !self.filter_len.trim().is_empty(),
            TraceCol::Data => !self.filter_data.trim().is_empty(),
            TraceCol::Info => !self.filter_info.trim().is_empty(),
            _ => false,
        }
    }

    fn applied_col_query(&self, col: TraceCol) -> String {
        match col {
            TraceCol::Time => self.filter_time.clone(),
            TraceCol::Id => self.filter_id.clone(),
            TraceCol::Name => self.filter_name.clone(),
            TraceCol::Len => self.filter_len.clone(),
            TraceCol::Data => self.filter_data.clone(),
            TraceCol::Info => self.filter_info.clone(),
            _ => self.filter_col_q.get(&col).cloned().unwrap_or_default(),
        }
    }

    fn open_trace_filter_popup(&mut self, col: TraceCol, pos: egui::Pos2) {
        self.trace_col_popup = Some(TraceFilterPopup {
            col,
            pos,
            draft_q: self.applied_col_query(col),
            draft_sel: self.filter_sel.get(&col).cloned().unwrap_or_default(),
        });
    }

    fn trace_filter_popup(&mut self, ctx: &egui::Context, hdr_rect: egui::Rect) {
        let Some(mut popup) = self.trace_col_popup.take() else {
            return;
        };
        let col = popup.col;
        let has_value_list = col != TraceCol::Time;
        if has_value_list {
            self.ensure_col_candidates(col);
        }
        let candidates: Vec<ColCand> = if has_value_list {
            self.col_value_cache.get(&col).cloned().unwrap_or_default()
        } else {
            Vec::new()
        };
        let mut close = false;
        let mut apply = false;
        let mut win_rect: Option<egui::Rect> = None;
        let title = format!("筛选 · {}", col.title());
        let (hint, hint2) = match col {
            TraceCol::Time => (
                "相对日志起点的时间（秒）：100-150 / >=300 / <=5",
                "如 100-150 或 >=300",
            ),
            TraceCol::Channel => (
                "通道号或总线名包含；勾选下方通道精确筛选（可多选）",
                "如 1 / Powertrain",
            ),
            TraceCol::ChannelName => (
                "通道名称包含（不区分大小写）；勾选下方值精确筛选",
                "如 Powertrain / Body",
            ),
            TraceCol::Dir => ("方向包含；勾选下方值精确筛选（可多选）", "如 Rx / Tx"),
            TraceCol::Kind => ("帧类型包含；勾选下方值精确筛选（可多选）", "如 CAN / ETH"),
            TraceCol::Id => (
                "十六进制 ID，包含匹配；多个用逗号分隔（如 1 或 2D0,1A7）",
                "如 1 或 2D0, 1A7",
            ),
            TraceCol::Name => ("报文名包含（不区分大小写）", "如 PT_MotorInfo 或 BDY_"),
            TraceCol::Len => ("帧长度：8 / >=8 / <=12 / 8-64", "如 >=8 或 8-12"),
            TraceCol::Data => ("数据字节片段（hex，忽略空格）", "如 01 19 或 0119"),
            TraceCol::Tp => (
                "CAN-TP 标记包含；勾选下方值精确筛选（如 SF 8 / FF 32B / CF 1 / FC CTS）",
                "如 FF / FC / 孤立",
            ),
            TraceCol::Info => (
                "信号摘要 / ETH 摘要包含（不区分大小写）",
                "如 车速 / TCP",
            ),
            c if c.is_eth_only() => {
                let h = match c {
                    TraceCol::SrcMac => "源 MAC 包含，如 02:00",
                    TraceCol::DstMac => "目的 MAC 包含，如 FF:FF",
                    TraceCol::Vlan => "VLAN 包含，如 100",
                    TraceCol::EtherType => "EtherType 包含，如 0x0800 / IPv4 / ARP",
                    TraceCol::SrcIp => "源 IP 包含，如 172.20",
                    TraceCol::DstIp => "目的 IP 包含，如 239.127",
                    TraceCol::Protocol => "协议包含，如 TCP / UDP / ICMP",
                    TraceCol::SrcPort => "源端口包含，如 30490",
                    TraceCol::DstPort => "目的端口包含，如 3000",
                    _ => "包含匹配",
                };
                (h, h)
            }
            _ => ("包含匹配", "包含匹配"),
        };
        let resp = egui::Window::new(title)
            .id(egui::Id::new("trace_col_filter_popup"))
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(false)
            .title_bar(true)
            .fixed_pos(popup.pos)
            .show(ctx, |ui| {
                ui.set_min_width(if has_value_list { 310.0 } else { 270.0 });
                ui.label(RichText::new(hint).color(weak()).size(11.0));
                ui.add(
                    egui::TextEdit::singleline(&mut popup.draft_q)
                        .hint_text(hint2)
                        .desired_width(f32::INFINITY),
                );
                if has_value_list {
                    if candidates.is_empty() {
                        ui.label(
                            RichText::new("当前日志没有该列的候选值")
                                .color(weak())
                                .size(11.0),
                        );
                    } else {
                        let q = popup.draft_q.clone();
                        let mode = match col {
                            TraceCol::Id => ValueQueryMode::HexTokens,
                            TraceCol::Data => ValueQueryMode::HexConcat,
                            TraceCol::Len => ValueQueryMode::NumberRange,
                            _ => ValueQueryMode::Text,
                        };
                        value_filter_checklist(
                            ui,
                            col.key(),
                            &candidates,
                            &q,
                            &mut popup.draft_sel,
                            mode,
                        );
                    }
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button("应用").clicked() {
                        apply = true;
                    }
                    if ui.button("清除该列筛选").clicked() {
                        match col {
                            TraceCol::Time => self.filter_time.clear(),
                            TraceCol::Id => self.filter_id.clear(),
                            TraceCol::Name => self.filter_name.clear(),
                            TraceCol::Len => self.filter_len.clear(),
                            TraceCol::Data => self.filter_data.clear(),
                            TraceCol::Info => self.filter_info.clear(),
                            _ => {
                                self.filter_col_q.remove(&col);
                            }
                        }
                        self.filter_sel.remove(&col);
                        popup.draft_q.clear();
                        popup.draft_sel.clear();
                        self.filter_dirty = true;
                    }
                    if ui.button("关闭").clicked() {
                        close = true;
                    }
                });
            });
        if let Some(r) = resp {
            win_rect = Some(r.response.rect);
        }
        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
        let outside_click = ctx.input(|i| {
            i.pointer.any_click()
                && i.pointer
                    .interact_pos()
                    .map(|p| {
                        !win_rect.map(|r| r.contains(p)).unwrap_or(false)
                            && !hdr_rect.contains(p)
                    })
                    .unwrap_or(false)
        });
        if enter {
            apply = true;
        } else if esc || outside_click {
            close = true;
        }
        if apply {
            match col {
                TraceCol::Time => self.filter_time = popup.draft_q.clone(),
                TraceCol::Id => self.filter_id = popup.draft_q.clone(),
                TraceCol::Name => self.filter_name = popup.draft_q.clone(),
                TraceCol::Len => self.filter_len = popup.draft_q.clone(),
                TraceCol::Data => self.filter_data = popup.draft_q.clone(),
                TraceCol::Info => self.filter_info = popup.draft_q.clone(),
                _ => {
                    if popup.draft_q.trim().is_empty() {
                        self.filter_col_q.remove(&col);
                    } else {
                        self.filter_col_q.insert(col, popup.draft_q.clone());
                    }
                }
            }
            if popup.draft_sel.is_empty() {
                self.filter_sel.remove(&col);
            } else {
                self.filter_sel.insert(col, popup.draft_sel.clone());
            }
            self.filter_dirty = true;
            close = true;
        }
        if !close {
            self.trace_col_popup = Some(popup);
        }
    }

    fn jump_edge(&mut self, to_end: bool) {
        if self.log.is_none() {
            return;
        }
        let max_rel = self.log_max_rel();
        let target = if to_end { max_rel } else { 0.0 };
        let mut shifted = false;
        if let Some((a, b)) = self.trace_time_window {
            let eps = TRACE_WINDOW_EPS;
            if target < a - eps || target > b + eps {
                let span = (b - a).max(0.0);
                let (ns, ne) = if to_end {
                    let ne = max_rel;
                    ((ne - span).max(0.0), ne)
                } else {
                    let ns = 0.0;
                    (ns, (ns + span).min(max_rel).max(ns))
                };
                self.trace_time_window = Some((ns, ne));
                self.trace_window_auto = false;
                self.trace_window_locked = true;
                self.view_dirty = true;
                shifted = true;
            }
        }
        if shifted {
            self.rebuild_view();
        }
        if self.view_rows.is_empty() {
            return;
        }
        self.jump_row = Some(if to_end { self.view_rows.len() - 1 } else { 0 });
    }

    fn do_jump(&mut self) {
        let raw = self
            .jump_time
            .trim()
            .trim_end_matches(['s', 'S'])
            .trim()
            .to_string();
        let Some(t) = raw.parse::<f64>().ok().filter(|v| v.is_finite()) else {
            self.status = "跳转时间格式无效：请输入相对日志起点的秒数，例如 12.5".into();
            return;
        };
        if self.log.is_none() {
            return;
        }
        let max_rel = self.log_max_rel();
        let mut win_shifted = false;
        if let Some((a, b)) = self.trace_time_window {
            let eps = TRACE_WINDOW_EPS;
            if t < a - eps || t > b + eps {
                let span = (b - a).max(0.0);
                let center = t.clamp(0.0, max_rel);
                let mut ns = (center - span * 0.5).clamp(0.0, max_rel);
                let mut ne = (ns + span).min(max_rel);
                if ne < ns {
                    ne = ns;
                }
                if ne - ns < span {
                    ns = (ne - span).max(0.0);
                }
                self.trace_time_window = Some((ns, ne));
                self.trace_window_auto = false;
                self.trace_window_locked = true;
                self.view_dirty = true;
                win_shifted = true;
            }
        }
        if self.filter_dirty {
            self.rebuild_filter();
        }
        if self.view_dirty {
            self.rebuild_view();
        }
        let Some(log) = &self.log else { return };
        let rows = &self.view_rows;
        if rows.is_empty() {
            return;
        }
        let t_abs = log.t0 + t;
        let pos = match self.trace_sort {
            Some((TraceCol::Time, asc)) => {
                if asc {
                    rows.partition_point(|&i| log.frames[i].ts() < t_abs)
                } else {
                    rows.partition_point(|&i| log.frames[i].ts() > t_abs)
                }
            }
            _ => rows
                .iter()
                .position(|&i| log.frames[i].ts() >= t_abs)
                .unwrap_or(rows.len() - 1),
        }
        .min(rows.len() - 1);
        let frame_idx = rows[pos];
        let actual = log.frames[frame_idx].ts() - log.t0;
        self.jump_row = Some(pos);
        self.selected_row = Some(frame_idx);
        let extra = if win_shifted { "，时间窗已平移" } else { "" };
        self.status = format!(
            "已跳转到 t = {:.6} s（第 {} 行{}）",
            actual,
            pos + 1,
            extra
        );
    }

    fn export_trace_csv(&mut self) {
        if self.cantp_dirty {
            self.ensure_cantp();
        }
        let Some(log) = &self.log else { return };
        let default_name = log
            .path
            .file_stem()
            .map(|s| format!("{}_trace.csv", s.to_string_lossy()))
            .unwrap_or_else(|| "trace.csv".into());
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("CSV", &["csv"])
            .save_file()
        else {
            return;
        };
        let cols: Vec<TraceCol> = TRACE_COLS
            .iter()
            .copied()
            .filter(|c| c.visible(&self.columns))
            .collect();
        let t0 = log.t0;
        let base_unix = log.base_unix;
        let result: Result<usize, String> = (|| {
            use std::io::Write;
            let file = std::fs::File::create(&path).map_err(|e| format!("创建文件失败: {e}"))?;
            let mut w = std::io::BufWriter::new(file);
            let header: Vec<String> = cols.iter().map(|c| csv_escape(self.col_title(*c))).collect();
            writeln!(w, "{}", header.join(",")).map_err(|e| e.to_string())?;
            for &idx in &self.view_rows {
                let frame = &self.log.as_ref().unwrap().frames[idx];
                let eth_info = match frame {
                    Frame::Eth(e) => Some(log::pcap::parse_eth(&e.bytes)),
                    _ => None,
                };
                let row: Vec<String> = cols
                    .iter()
                    .map(|c| {
                        csv_escape(&self.cell_text_cached(
                            idx,
                            frame,
                            eth_info.as_ref(),
                            t0,
                            base_unix,
                            *c,
                        ))
                    })
                    .collect();
                writeln!(w, "{}", row.join(",")).map_err(|e| e.to_string())?;
            }
            w.flush().map_err(|e| e.to_string())?;
            Ok(self.view_rows.len())
        })();
        match result {
            Ok(n) => self.status = format!("已导出 {n} 行到 {}", path.display()),
            Err(e) => self.status = format!("导出失败: {e}"),
        }
    }

    fn cell_text(
        &self,
        frame_idx: usize,
        frame: &Frame,
        t0: f64,
        base_unix: Option<f64>,
        col: TraceCol,
    ) -> String {
        let eth_info = match frame {
            Frame::Eth(e) => Some(log::pcap::parse_eth(&e.bytes)),
            _ => None,
        };
        self.cell_text_cached(frame_idx, frame, eth_info.as_ref(), t0, base_unix, col)
    }

    fn cell_text_cached(
        &self,
        frame_idx: usize,
        frame: &Frame,
        eth_info: Option<&EthInfo>,
        t0: f64,
        base_unix: Option<f64>,
        col: TraceCol,
    ) -> String {
        let nz = |s: &str| {
            if s.is_empty() {
                "—".to_string()
            } else {
                s.to_string()
            }
        };
        match frame {
            Frame::Can(f) => match col {
                TraceCol::Time => self.time_text(f.ts, t0, base_unix),
                TraceCol::Channel => format!("{}", f.channel),
                TraceCol::ChannelName => self.channel_name(frame),
                TraceCol::Dir => match f.dir_tx {
                    Some(true) => "Tx".into(),
                    Some(false) => "Rx".into(),
                    None => "—".into(),
                },
                TraceCol::Kind => {
                    if f.fd {
                        if f.brs {
                            "CAN FD BRS".into()
                        } else {
                            "CAN FD".into()
                        }
                    } else {
                        "CAN".into()
                    }
                }
                TraceCol::Id => {
                    if f.extended {
                        format!("{:08X}", f.id)
                    } else {
                        format!("{:03X}", f.id)
                    }
                }
                TraceCol::Name => self
                    .dbs
                    .get(&f.channel)
                    .and_then(|db| db.message(f.id, f.extended))
                    .map(|m| m.name.clone())
                    .unwrap_or_else(|| "(未定义)".into()),
                TraceCol::Len => format!("{}", f.data.len()),
                TraceCol::Data => f
                    .data
                    .iter()
                    .map(|b| format!("{b:02X}"))
                    .collect::<Vec<_>>()
                    .join(" "),
                TraceCol::Tp => self.tp_label(frame_idx),
                TraceCol::Info => self.signal_summary(f),
                _ => "—".into(),
            },
            Frame::Eth(e) => {
                let parsed;
                let info = match eth_info {
                    Some(i) => i,
                    None => {
                        parsed = log::pcap::parse_eth(&e.bytes);
                        &parsed
                    }
                };
                match col {
                    TraceCol::Time => self.time_text(e.ts, t0, base_unix),
                    TraceCol::Channel => format!("{}", e.channel),
                    TraceCol::ChannelName => self.channel_name(frame),
                    TraceCol::Dir => match e.dir_tx {
                        Some(true) => "Tx".into(),
                        Some(false) => "Rx".into(),
                        None => "—".into(),
                    },
                    TraceCol::Kind => "ETH".into(),
                    TraceCol::Id => "—".into(),
                    TraceCol::Name => nz(&info.app_name),
                    TraceCol::Len => format!("{}", e.bytes.len()),
                    TraceCol::Data => hex_preview(&e.bytes, 24),
                    TraceCol::Tp => "—".into(),
                    TraceCol::Info => info.summary.clone(),
                    TraceCol::SrcMac => nz(&info.src_mac),
                    TraceCol::DstMac => nz(&info.dst_mac),
                    TraceCol::Vlan => match info.vlan {
                        Some(v) => match info.vlan_pcp {
                            Some(p) if p > 0 => format!("{v} (PCP {p})"),
                            _ => format!("{v}"),
                        },
                        None => "—".into(),
                    },
                    TraceCol::EtherType => {
                        if info.ethertype != 0 {
                            format!("0x{:04X} {}", info.ethertype, info.ethertype_name)
                        } else {
                            "—".into()
                        }
                    }
                    TraceCol::SrcIp => nz(&info.src_ip),
                    TraceCol::DstIp => nz(&info.dst_ip),
                    TraceCol::Protocol => nz(&info.protocol),
                    TraceCol::SrcPort => info
                        .src_port
                        .map(|p| p.to_string())
                        .unwrap_or_else(|| "—".into()),
                    TraceCol::DstPort => info
                        .dst_port
                        .map(|p| p.to_string())
                        .unwrap_or_else(|| "—".into()),
                }
            }
            Frame::Error(e) => match col {
                TraceCol::Time => self.time_text(e.ts, t0, base_unix),
                TraceCol::Channel => format!("{}", e.channel),
                TraceCol::ChannelName => self.channel_name(frame),
                TraceCol::Dir => "—".into(),
                TraceCol::Kind => "ERR".into(),
                TraceCol::Id => "—".into(),
                TraceCol::Name => e.text.clone(),
                TraceCol::Len | TraceCol::Data | TraceCol::Info => String::new(),
                _ => "—".into(),
            },
        }
    }

    fn signal_summary(&self, f: &CanFrame) -> String {
        can_info_text(&self.dbs, f)
    }

    fn trace_detail_splitter(&mut self, ui: &mut egui::Ui, detail_h: f32, max_h: f32) {
        let (rect, resp) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), TRACE_DETAIL_BAR_H),
            Sense::click_and_drag(),
        );
        let resp = resp.on_hover_text("上下拖动调整报文详情高度，双击恢复默认高度");
        let active = resp.dragged();
        let hovered = resp.hovered();
        if hovered || active {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        }
        if resp.dragged() {
            let dy = resp.drag_delta().y;
            if dy != 0.0 {
                self.trace_detail_height =
                    (detail_h - dy).clamp(TRACE_DETAIL_MIN_H, max_h);
                ui.ctx().request_repaint();
            }
        }
        if resp.double_clicked() {
            self.trace_detail_height = DEFAULT_TRACE_DETAIL_H;
            ui.ctx().request_repaint();
        }
        let fill = if active {
            header_bg().lerp_to_gamma(accent(), 0.32)
        } else if hovered {
            header_bg().lerp_to_gamma(accent(), 0.20)
        } else {
            header_bg().lerp_to_gamma(weak(), 0.10)
        };
        let line = if hovered || active {
            accent()
        } else {
            border().lerp_to_gamma(weak(), 0.45)
        };
        let pill = if hovered || active {
            accent()
        } else {
            weak().lerp_to_gamma(border(), 0.35)
        };
        let p = ui.painter();
        p.rect_filled(rect, 0.0, fill);
        p.line_segment(
            [rect.left_top(), rect.right_top()],
            Stroke::new(1.0, line),
        );
        let center = rect.center();
        let pill_rect = egui::Rect::from_center_size(
            center,
            egui::vec2(52.0, 5.0),
        );
        p.rect_filled(pill_rect, 2.5, pill);
    }

    fn trace_detail(&mut self, ui: &mut egui::Ui) {
        if self.cantp_dirty {
            self.ensure_cantp();
        }
        ui.label(RichText::new("选中报文详情").strong());
        let Some(idx) = self.selected_row else {
            ui.label(RichText::new("点击 Trace 任意一行查看解码信号").color(weak()));
            return;
        };
        let Some(log) = &self.log else { return };
        let Some(frame) = log.frames.get(idx) else {
            return;
        };
        let t0 = log.t0;
        match frame {
            Frame::Can(f) => {
                let rel = f.ts - t0;
                let id_label = if f.extended {
                    format!("{:08X}", f.id)
                } else {
                    format!("{:03X}", f.id)
                };
                let kind = if f.fd {
                    if f.brs {
                        "CAN FD BRS"
                    } else {
                        "CAN FD"
                    }
                } else {
                    "CAN"
                };
                let bus_name = self.buses_label(f.channel);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("CH{}", f.channel))
                            .strong()
                            .color(accent()),
                    );
                    ui.label(RichText::new(bus_name).color(weak()));
                    ui.label(RichText::new(format!("t = {:.6} s", rel)).monospace());
                    if let Some(base) = log.base_unix {
                        ui.label(
                            RichText::new(format!(
                                "({} / {})",
                                format_unix_abs(base + f.ts),
                                format_unix_abs(base + t0)
                            ))
                            .color(weak())
                            .monospace()
                            .size(11.5),
                        );
                    }
                    ui.label(
                        RichText::new(if f.dir_tx == Some(true) { "Tx" } else { "Rx" })
                            .monospace(),
                    );
                    ui.label(RichText::new(kind).monospace());
                    ui.label(RichText::new(format!("ID 0x{id_label}")).monospace());
                    ui.label(RichText::new(format!("DLC {}", f.data.len())).monospace());
                });
                let hex = f
                    .data
                    .iter()
                    .map(|b| format!("{b:02X}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                ui.label(RichText::new(format!("数据  {hex}")).monospace().size(12.0));
                self.cantp_detail(ui, idx);
                match self.decode_frame(f) {
                    Some((msg, decoded)) => {
                        ui.label(
                            RichText::new(format!("报文  {}   {}", msg.name, msg.comment))
                                .color(weak())
                                .size(12.0),
                        );
                        egui::Grid::new("sig_detail_grid")
                            .num_columns(5)
                            .striped(true)
                            .spacing([16.0, 4.0])
                            .show(ui, |ui| {
                                for h in ["信号", "物理值", "单位", "值表", "备注"] {
                                    ui.label(
                                        RichText::new(h).strong().color(weak()).size(12.0),
                                    );
                                }
                                ui.end_row();
                                for d in &decoded {
                                    let key = SignalKey {
                                        channel: f.channel,
                                        msg_id: f.id,
                                        extended: f.extended,
                                        msg_name: msg.name.clone(),
                                        sig_name: d.name.clone(),
                                    };
                                    let sig_resp = ui
                                        .add(
                                            egui::Label::new(
                                                RichText::new(&d.name)
                                                    .monospace()
                                                    .size(12.0),
                                            )
                                            .selectable(false)
                                            .sense(egui::Sense::drag()),
                                        )
                                        .on_hover_text(
                                            "按住拖到 Graphics 窗口添加曲线",
                                        );
                                    sig_resp.dnd_set_drag_payload(key);
                                    ui.label(
                                        RichText::new(format!("{}", d.value))
                                            .monospace()
                                            .size(12.0),
                                    );
                                    ui.label(RichText::new(&d.unit).size(12.0));
                                    ui.label(
                                        RichText::new(d.text.as_deref().unwrap_or(""))
                                            .size(12.0),
                                    );
                                    ui.label(
                                        RichText::new(&d.comment).color(weak()).size(12.0),
                                    );
                                    ui.end_row();
                                }
                            });
                    }
                    None => {
                        ui.label(
                            RichText::new("当前通道未绑定 DBC 或该 ID 未定义").color(weak()),
                        );
                    }
                }
            }
            Frame::Eth(e) => {
                let info = log::pcap::describe_eth(&e.bytes);
                ui.label(
                    RichText::new(format!(
                        "CH{}  t = {:.6} s  ETH  len {}",
                        e.channel,
                        e.ts - t0,
                        e.bytes.len()
                    ))
                    .monospace(),
                );
                ui.label(RichText::new(info).color(weak()));
                ui.label(
                    RichText::new(hex_preview(&e.bytes, 64))
                        .monospace()
                        .size(12.0),
                );
            }
            Frame::Error(e) => {
                ui.label(
                    RichText::new(format!(
                        "CH{}  t = {:.6} s  错误帧  {}",
                        e.channel,
                        e.ts - t0,
                        e.text
                    ))
                    .monospace(),
                );
            }
        }
    }

    // ---------- graphics window ----------

    fn graph_color(&self, key: &SignalKey) -> Color32 {
        let i = self
            .selected_signals
            .iter()
            .position(|k| k == key)
            .unwrap_or(0);
        graph_palette()[i % graph_palette().len()]
    }

    fn graph_axis_pair(&self, key: &SignalKey) -> AxisPair {
        self.graph_signal_axes.get(key).copied().unwrap_or_default()
    }

    fn graph_clear_views(&mut self) {
        self.graph_zoom = None;
        self.graph_y_scale = 1.0;
        self.graph_y_pan = 0.0;
        self.graph_sig_zoom.clear();
        self.graph_sig_y_scale.clear();
        self.graph_sig_y_pan.clear();
        self.graph_drag_signal = None;
    }

    fn graph_axis_dlg_target_for(&self) -> Option<SignalKey> {
        let is_candidate =
            |k: &SignalKey| self.graph_x_signal.as_ref() != Some(k);
        if let Some(k) = self.graph_axis_dlg_target.as_ref() {
            if self.selected_signals.contains(k) && is_candidate(k) {
                return Some(k.clone());
            }
        }
        self.selected_signals
            .iter()
            .filter(|k| is_candidate(k))
            .find(|k| !self.graph_hidden.contains(*k))
            .cloned()
            .or_else(|| {
                self.selected_signals
                    .iter()
                    .find(|k| is_candidate(k))
                    .cloned()
            })
    }

    fn reload_graph_axis_dlg(&mut self) {
        self.graph_axis_dlg_is_sep = self.graph_y_separate;
        self.graph_axis_dlg_error.clear();
        if self.graph_axis_dlg_is_sep {
            let target = self.graph_axis_dlg_target_for();
            self.graph_axis_dlg_target = target.clone();
            let pair = target
                .as_ref()
                .map(|k| self.graph_axis_pair(k))
                .unwrap_or_default();
            self.graph_axis_dlg_x = AxisDraft::from_format(&pair.x);
            self.graph_axis_dlg_y = AxisDraft::from_format(&pair.y);
        } else {
            self.graph_axis_dlg_target = None;
            self.graph_axis_dlg_x = AxisDraft::from_format(&self.graph_axis_x);
            self.graph_axis_dlg_y = AxisDraft::from_format(&self.graph_axis_y);
        }
    }

    fn open_graph_settings_dialog(&mut self) {
        self.show_graph_display = true;
        self.graph_axis_dlg_is_sep = self.graph_y_separate;
        self.reload_graph_axis_dlg();
    }

    fn commit_graph_axis_format(
        &mut self,
        target: Option<&SignalKey>,
        x: Option<AxisFormat>,
        y: Option<AxisFormat>,
    ) {
        if let Some(key) = target {
            let mut pair = self.graph_axis_pair(key);
            if let Some(nx) = x {
                let range_changed = pair.x.min != nx.min || pair.x.max != nx.max;
                pair.x = nx;
                if range_changed {
                    self.graph_sig_zoom.remove(key);
                    if !self.graph_x_per_subplot {
                        self.graph_zoom = None;
                    }
                }
            }
            if let Some(ny) = y {
                let range_changed = pair.y.min != ny.min || pair.y.max != ny.max;
                pair.y = ny;
                if range_changed {
                    self.graph_sig_y_scale.remove(key);
                    self.graph_sig_y_pan.remove(key);
                }
            }
            if pair == AxisPair::default() {
                self.graph_signal_axes.remove(key);
            } else {
                self.graph_signal_axes.insert(key.clone(), pair);
            }
        } else {
            if let Some(nx) = x {
                if self.graph_axis_x.min != nx.min || self.graph_axis_x.max != nx.max {
                    self.graph_zoom = None;
                }
                self.graph_axis_x = nx;
            }
            if let Some(ny) = y {
                if self.graph_axis_y.min != ny.min || self.graph_axis_y.max != ny.max {
                    self.graph_y_scale = 1.0;
                    self.graph_y_pan = 0.0;
                }
                self.graph_axis_y = ny;
            }
        }
        self.save_settings();
    }

    fn graph_add_signal(&mut self, key: SignalKey) {
        if !self.selected_signals.contains(&key) {
            self.selected_signals.push(key.clone());
            self.series_dirty = true;
        }
        if !self.graph_units.contains_key(&key) {
            if let Some(info) = self.catalog.iter().find(|i| i.key == key) {
                self.graph_units.insert(key, info.unit.clone());
            }
        }
    }

    fn graph_remove_signal(&mut self, key: &SignalKey) {
        self.selected_signals.retain(|k| k != key);
        self.graph_hidden.remove(key);
        self.graph_signal_axes.remove(key);
        self.graph_sig_zoom.remove(key);
        self.graph_sig_y_scale.remove(key);
        self.graph_sig_y_pan.remove(key);
        if self.graph_drag_signal.as_ref() == Some(key) {
            self.graph_drag_signal = None;
        }
        if self.graph_axis_dlg_target.as_ref() == Some(key) {
            self.graph_axis_dlg_target = None;
        }
        if self.graph_x_signal.as_ref() == Some(key) {
            self.graph_x_signal = None;
            self.graph_zoom = None;
            self.graph_cursor_a = None;
            self.graph_cursor_b = None;
        }
        self.series_dirty = true;
    }

    fn graph_current_value(&self, key: &SignalKey) -> Option<f64> {
        let x_series = self
            .graph_x_signal
            .as_ref()
            .and_then(|k| self.series.get(k));
        let xv = if self.graph_diff {
            self.graph_cursor_a
        } else {
            self.graph_cursor_a.or(self.graph_hover_x)
        };
        if let Some(xv) = xv {
            if let Some(v) = graph_value_at(&self.series, x_series, key, xv) {
                return Some(v);
            }
        }
        if let Some(pts) = self.series.get(key) {
            for (_, v) in pts.iter().rev() {
                if v.is_finite() {
                    return Some(*v);
                }
            }
        }
        None
    }

    fn graph_x_auto_range(&self) -> (f64, f64) {
        if let Some(xk) = &self.graph_x_signal {
            if let Some(&(vmin, vmax, _, _)) = self.series_range.get(xk) {
                let span = (vmax - vmin).abs();
                let pad = if span < 1e-12 { 1.0 } else { span * 0.05 };
                return (vmin - pad, vmax + pad);
            }
            return (0.0, 1.0);
        }
        match &self.log {
            Some(log) => (0.0, (log.t_end - log.t0).max(1e-6)),
            None => (0.0, 1.0),
        }
    }

    fn graph_sig_x_base(&self, key: &SignalKey) -> (f64, f64) {
        let (a, b) = self.graph_x_auto_range();
        self.graph_axis_pair(key).x.base_range(a, b)
    }

    fn graph_sig_y_base(&self, key: &SignalKey) -> (f64, f64) {
        let (a, b) = self
            .series_range
            .get(key)
            .map(|r| (r.0, r.1))
            .unwrap_or((0.0, 1.0));
        let (pa, pb) = pad_y_range(a, b);
        self.graph_axis_pair(key).y.base_range(pa, pb)
    }

    fn graph_full_range(&self) -> (f64, f64) {
        let (a, b) = self.graph_x_auto_range();
        self.graph_axis_x.base_range(a, b)
    }

    fn graph_shared_sig_x_base(&self) -> (f64, f64) {
        let (a, b) = self.graph_x_auto_range();
        AxisFormat::default().base_range(a, b)
    }

    fn graph_sig_x_view_global(&self, base: (f64, f64)) -> (f64, f64) {
        let ref_base = self.graph_shared_sig_x_base();
        let (ra, rb) = clamp_x_view(ref_base, self.graph_zoom);
        let ref_span = (ref_base.1 - ref_base.0).max(1e-12);
        let f0 = (ra - ref_base.0) / ref_span;
        let f1 = (rb - ref_base.0) / ref_span;
        let span = (base.1 - base.0).max(1e-12);
        (base.0 + f0 * span, base.0 + f1 * span)
    }

    fn graph_view_range(&self) -> (f64, f64) {
        let base = if self.graph_y_separate && !self.graph_x_per_subplot {
            self.graph_shared_sig_x_base()
        } else {
            self.graph_full_range()
        };
        clamp_x_view(base, self.graph_zoom)
    }

    fn snap_graph_x(&mut self, raw: f64) -> f64 {
        let visible: Vec<SignalKey> = self
            .selected_signals
            .iter()
            .filter(|k| {
                !self.graph_hidden.contains(*k)
                    && self.graph_x_signal.as_ref() != Some(*k)
            })
            .cloned()
            .collect();
        let x_key = self.graph_x_signal.clone();
        let xy = x_key
            .as_ref()
            .map(|k| self.series.get(k).map(|p| !p.is_empty()).unwrap_or(false))
            .unwrap_or(false);
        ensure_graph_snap(
            &mut self.graph_snap,
            self.series_ver,
            &self.series,
            &visible,
            xy,
            x_key.as_ref(),
        );
        snap_nearest(&self.graph_snap.vals, raw)
    }

    fn step_active_cursor(&mut self, dir: i32) -> Option<f64> {
        if self.graph_snap.vals.is_empty() {
            return None;
        }
        let active = if self.graph_diff && self.graph_active_cursor == 2 {
            2
        } else {
            1
        };
        let cur = if active == 2 {
            self.graph_cursor_b
        } else {
            self.graph_cursor_a
        }?;
        let idx = snap_index(&self.graph_snap.vals, cur);
        let last = self.graph_snap.vals.len() - 1;
        let ni = if dir < 0 {
            idx.saturating_sub(1)
        } else {
            (idx + 1).min(last)
        };
        let nv = self.graph_snap.vals[ni];
        if active == 2 {
            self.graph_cursor_b = Some(nv);
        } else {
            self.graph_cursor_a = Some(nv);
        }
        Some(nv)
    }

    fn snap_existing_cursors(&mut self) {
        if self.graph_snap.vals.is_empty() {
            return;
        }
        if let Some(ca) = self.graph_cursor_a {
            let s = snap_nearest(&self.graph_snap.vals, ca);
            if s != ca {
                self.graph_cursor_a = Some(s);
            }
        }
        if let Some(cb) = self.graph_cursor_b {
            let s = snap_nearest(&self.graph_snap.vals, cb);
            if s != cb {
                self.graph_cursor_b = Some(s);
            }
        }
    }

    fn graph_zoom_factor(&mut self, factor: f64) {
        if self.graph_y_separate && self.graph_x_per_subplot {
            let visible: Vec<SignalKey> = self
                .selected_signals
                .iter()
                .filter(|k| {
                    !self.graph_hidden.contains(*k)
                        && self.graph_x_signal.as_ref() != Some(*k)
                })
                .cloned()
                .collect();
            if !visible.is_empty() {
                for key in visible {
                    let base = self.graph_sig_x_base(&key);
                    let view = clamp_x_view(base, self.graph_sig_zoom.get(&key).copied());
                    let next = zoom_x_view_factor(base, view, factor);
                    match next {
                        Some(z) => {
                            self.graph_sig_zoom.insert(key, z);
                        }
                        None => {
                            self.graph_sig_zoom.remove(&key);
                        }
                    }
                }
                return;
            }
        }
        let base = if self.graph_y_separate {
            self.graph_shared_sig_x_base()
        } else {
            self.graph_full_range()
        };
        let view = clamp_x_view(base, self.graph_zoom);
        self.graph_zoom = zoom_x_view_factor(base, view, factor);
    }

    fn export_graph_csv(&self) -> Result<String, String> {
        use std::io::Write;
        let path = self.graph_export_path.trim().to_string();
        if path.is_empty() {
            return Err("请指定保存路径".into());
        }
        let x_key = self.graph_x_signal.clone();
        let xy = x_key
            .as_ref()
            .map(|k| self.series.get(k).map(|p| !p.is_empty()).unwrap_or(false))
            .unwrap_or(false);
        let cols: Vec<SignalKey> = self
            .selected_signals
            .iter()
            .filter(|k| self.graph_export_sel.contains(*k))
            .filter(|k| !(xy && x_key.as_ref() == Some(*k)))
            .cloned()
            .collect();
        if cols.is_empty() {
            return Err("没有选择要导出的信号".into());
        }
        let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
        if self.graph_export_range == 1 {
            let (a, b) = self.graph_view_range();
            lo = a;
            hi = b;
        }
        let abs_origin: Option<f64> = if self.time_format == TimeFormat::Absolute && !xy {
            self.log.as_ref().and_then(|l| match l.base_unix {
                Some(b) if b.abs() > 1.0e8 => Some(b + l.t0),
                _ => None,
            })
        } else {
            None
        };
        let x_ser: Option<&[(f64, f64)]> = if xy {
            x_key
                .as_ref()
                .and_then(|k| self.series.get(k))
                .map(|v| v.as_slice())
        } else {
            None
        };
        let empty: &[(f64, f64)] = &[];
        let series: Vec<&[(f64, f64)]> = cols
            .iter()
            .map(|k| {
                self.series
                    .get(k)
                    .map(|v| v.as_slice())
                    .unwrap_or(empty)
            })
            .collect();
        let mut ptr: Vec<usize> = vec![0; cols.len()];
        let mut last: Vec<Option<f64>> = vec![None; cols.len()];
        for j in 0..cols.len() {
            let pts = series[j];
            while ptr[j] < pts.len() && pts[ptr[j]].0 < lo {
                if pts[ptr[j]].1.is_finite() {
                    last[j] = Some(pts[ptr[j]].1);
                }
                ptr[j] += 1;
            }
        }
        let file = std::fs::File::create(&path).map_err(|e| format!("创建文件失败：{e}"))?;
        let mut w = std::io::BufWriter::new(file);
        let mut header: Vec<String> = Vec::new();
        if xy {
            let xk = x_key.as_ref().unwrap();
            header.push(format!("x_{}_{}", xk.msg_name, xk.sig_name));
        } else {
            header.push("time_s".to_string());
            if abs_origin.is_some() {
                header.push("time_abs".to_string());
            }
        }
        for k in &cols {
            header.push(format!("{}::{}", k.msg_name, k.sig_name));
        }
        writeln!(
            w,
            "{}",
            header
                .iter()
                .map(|h| csv_escape(h))
                .collect::<Vec<_>>()
                .join(",")
        )
        .map_err(|e| e.to_string())?;
        let mut rows: u64 = 0;
        loop {
            let mut next: Option<f64> = None;
            for j in 0..cols.len() {
                if let Some(&(t, _)) = series[j].get(ptr[j]) {
                    if t <= hi && next.map_or(true, |n| t < n) {
                        next = Some(t);
                    }
                }
            }
            let Some(t) = next else { break };
            for j in 0..cols.len() {
                let pts = series[j];
                while ptr[j] < pts.len() && pts[ptr[j]].0 <= t {
                    if pts[ptr[j]].1.is_finite() {
                        last[j] = Some(pts[ptr[j]].1);
                    }
                    ptr[j] += 1;
                }
            }
            let mut row: Vec<String> = Vec::with_capacity(cols.len() + 2);
            if xy {
                let xs = x_ser.unwrap_or(empty);
                row.push(
                    nearest_value(xs, t)
                        .map(|v| format!("{v:.6}"))
                        .unwrap_or_default(),
                );
            } else {
                row.push(format!("{t:.6}"));
                if let Some(origin) = abs_origin {
                    row.push(format_unix_abs(origin + t));
                }
            }
            for v in &last {
                row.push(match v {
                    Some(x) => format!("{x:.6}"),
                    None => String::new(),
                });
            }
            writeln!(w, "{}", row.join(",")).map_err(|e| e.to_string())?;
            rows += 1;
        }
        w.flush().map_err(|e| e.to_string())?;
        let ncols = cols.len() + if xy { 1 } else if abs_origin.is_some() { 2 } else { 1 };
        Ok(format!("已导出 {rows} 行 × {ncols} 列 -> {path}"))
    }

    fn graphics_window(&mut self, ui: &mut egui::Ui) {
        if self.log.is_none() {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(bg()))
                .show(ui, |ui| {
                    ui.add_space(((ui.available_height() - 74.0) * 0.45).max(0.0));
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("尚未加载日志").color(weak()));
                        ui.label(
                            RichText::new("打开日志并绑定含 DBC 的总线后即可绘制信号曲线")
                                .color(weak())
                                .size(12.0),
                        );
                        ui.label(
                            RichText::new("也可以把日志文件直接拖到此窗口加载")
                                .color(weak())
                                .size(12.0),
                        );
                        ui.add_space(8.0);
                        if flat_btn(ui, "打开日志…", true).clicked() {
                            self.open_log();
                        }
                    });
                });
            return;
        }
        if self.catalog_dirty {
            self.rebuild_catalog_visible();
        }
        if self.series_dirty {
            self.recompute_series();
        }

        // ---- toolbar ----
        egui::Panel::top("graph_toolbar")
            .frame(
                egui::Frame::new()
                    .fill(header_bg())
                    .inner_margin(Margin::symmetric(10, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 5.0);
                    if ghost_btn(ui, "适应全部")
                        .on_hover_text("Fit all signals：所有信号以合适的比例显示（清除交互缩放并回到坐标轴设置范围）")
                        .clicked()
                    {
                        self.graph_clear_views();
                    }
                    vsep(ui, 16.0);
                    {
                        let cfgs = self.graph_configs.clone();
                        let mut picked: Option<GraphConfig> = None;
                        let mut want_save = false;
                        let mut want_delete = false;
                        let cur_name = if self.graph_config_name.is_empty() {
                            "自定义".to_string()
                        } else {
                            self.graph_config_name.clone()
                        };
                        egui::ComboBox::from_id_salt("graph_config")
                            .width(140.0)
                            .popup_style(egui::containers::menu::menu_style.into())
                            .selected_text(format!("配置: {cur_name}"))
                            .show_ui(ui, |ui| {
                                for cfg in &cfgs {
                                    if ui
                                        .selectable_label(
                                            self.graph_config_name == cfg.name,
                                            &cfg.name,
                                        )
                                        .on_hover_text(format!(
                                            "{} 个信号",
                                            cfg.signals.len()
                                        ))
                                        .clicked()
                                    {
                                        picked = Some(cfg.clone());
                                    }
                                }
                                if cfgs.is_empty() {
                                    ui.label(
                                        RichText::new("还没有保存的配置").color(weak()).size(11.5),
                                    );
                                }
                                ui.separator();
                                if ui.button("保存当前为配置…").clicked() {
                                    want_save = true;
                                    ui.close();
                                }
                                if !self.graph_config_name.is_empty()
                                    && cfgs.iter().any(|c| c.name == self.graph_config_name)
                                    && ui.button("删除当前配置").clicked()
                                {
                                    want_delete = true;
                                    ui.close();
                                }
                            });
                        if let Some(cfg) = picked {
                            self.apply_graph_config(&cfg);
                        }
                        if want_save {
                            self.graph_cfg_name_edit = if self.graph_config_name.is_empty() {
                                "我的配置".to_string()
                            } else {
                                self.graph_config_name.clone()
                            };
                            self.show_graph_cfg_save = true;
                        }
                        if want_delete {
                            let name = self.graph_config_name.clone();
                            self.graph_configs.retain(|c| c.name != name);
                            self.graph_config_name.clear();
                            self.persist_graph_configs_change();
                        }
                    }
                    vsep(ui, 16.0);
                    ui.label(RichText::new("X 轴").color(weak()).size(12.0));
                    let x_label = match &self.graph_x_signal {
                        None if self.time_format == TimeFormat::Absolute => "时间".to_string(),
                        None => "时间 (s)".to_string(),
                        Some(k) => format!("信号 {}", truncate(&k.sig_name, 16)),
                    };
                    let mut pick_x: Option<Option<SignalKey>> = None;
                    egui::ComboBox::from_id_salt("graph_x_axis")
                        .width(160.0)
                        .popup_style(egui::containers::menu::menu_style.into())
                        .selected_text(x_label)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(self.graph_x_signal.is_none(), "时间 (s)")
                                .clicked()
                            {
                                pick_x = Some(None);
                            }
                            ui.separator();
                            if self.selected_signals.is_empty() {
                                ui.label(
                                    RichText::new("先在左侧添加信号").color(weak()).size(11.5),
                                );
                            }
                            for k in &self.selected_signals {
                                let on = self.graph_x_signal.as_ref() == Some(k);
                                if ui
                                    .selectable_label(
                                        on,
                                        format!("{} :: {}", k.msg_name, k.sig_name),
                                    )
                                    .clicked()
                                {
                                    pick_x = Some(Some(k.clone()));
                                }
                            }
                        });
                    if let Some(v) = pick_x {
                        if self.graph_x_signal != v {
                            self.graph_clear_views();
                            self.graph_cursor_a = None;
                            self.graph_cursor_b = None;
                        }
                        self.graph_x_signal = v;
                    }
                    if self.graph_x_signal.is_none() {
                        vsep(ui, 16.0);
                        let mut tf = self.time_format;
                        egui::ComboBox::from_id_salt("graph_time_format")
                            .width(172.0)
                            .popup_style(egui::containers::menu::menu_style.into())
                            .selected_text(tf.label())
                            .show_ui(ui, |ui| {
                                for opt in [TimeFormat::Relative, TimeFormat::Absolute] {
                                    ui.selectable_value(&mut tf, opt, opt.label());
                                }
                            });
                        if tf != self.time_format {
                            self.time_format = tf;
                            self.save_settings();
                        }
                    }
                    vsep(ui, 16.0);
                    if flat_toggle(ui, "独立子图", self.graph_y_separate)
                        .on_hover_text("每个信号显示在上下排列的独立子图中，各自拥有独立的 X/Y 轴；X 轴缩放方式可在右侧选择（默认全局缩放）")
                        .clicked()
                    {
                        self.graph_y_separate = !self.graph_y_separate;
                        self.graph_drag_signal = None;
                        self.save_settings();
                    }
                    if self.graph_y_separate {
                        let mut per_sub = self.graph_x_per_subplot;
                        let resp = egui::ComboBox::from_id_salt("graph_x_zoom_scope")
                            .width(132.0)
                            .popup_style(egui::containers::menu::menu_style.into())
                            .selected_text(if per_sub {
                                "X 轴：子图独立"
                            } else {
                                "X 轴：全局缩放"
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut per_sub,
                                    false,
                                    "全局缩放（所有子图联动）",
                                );
                                ui.selectable_value(&mut per_sub, true, "每个子图单独缩放");
                            })
                            .response;
                        resp.on_hover_text(
                            "独立子图模式下 X 轴的缩放方式：全局缩放时所有子图同步缩放/拖动，子图独立时各自缩放/拖动",
                        );
                        if per_sub != self.graph_x_per_subplot {
                            self.graph_x_per_subplot = per_sub;
                            self.graph_zoom = None;
                            self.graph_sig_zoom.clear();
                            self.graph_drag_signal = None;
                            self.save_settings();
                        }
                    }
                    if ghost_btn(ui, "坐标轴设置…")
                        .on_hover_text("设置 X/Y 轴范围、大/小刻度间隔、小数位、网格线与时间格式")
                        .clicked()
                    {
                        self.open_graph_settings_dialog();
                    }
                    if flat_toggle(ui, "显示信号值", self.graph_show_values)
                        .on_hover_text("在光标读数框中显示各信号数值")
                        .clicked()
                    {
                        self.graph_show_values = !self.graph_show_values;
                    }
                    vsep(ui, 16.0);
                    if ghost_btn(ui, "放大").on_hover_text("X 轴放大").clicked() {
                        self.graph_zoom_factor(0.8);
                    }
                    if ghost_btn(ui, "缩小").on_hover_text("X 轴缩小").clicked() {
                        self.graph_zoom_factor(1.25);
                    }
                    vsep(ui, 16.0);
                    let cur_on = self.graph_cursor_a.is_some() && !self.graph_diff;
                    if flat_toggle(ui, "测量光标", cur_on)
                        .on_hover_text("放置/清除测量光标 A（单击图面放置，吸附采样点；←/→ 逐点移动）")
                        .clicked()
                    {
                        if self.graph_cursor_a.is_some() {
                            self.graph_cursor_a = None;
                        } else {
                            let (a, b) = self.graph_view_range();
                            let x = self.snap_graph_x(a + (b - a) * 0.5);
                            self.graph_cursor_a = Some(x);
                            self.graph_active_cursor = 1;
                        }
                    }
                    if flat_toggle(ui, "差分光标", self.graph_diff)
                        .on_hover_text("A/B 双光标：显示 ΔX 与各信号 Δv，可拖拽竖线移动，←/→ 逐点移动当前光标")
                        .clicked()
                    {
                        self.graph_diff = !self.graph_diff;
                        if self.graph_diff {
                            let (a, b) = self.graph_view_range();
                            let sp = b - a;
                            if self.graph_cursor_a.is_none() {
                                let x = self.snap_graph_x(a + sp * 0.4);
                                self.graph_cursor_a = Some(x);
                            }
                            if self.graph_cursor_b.is_none() {
                                let x = self.snap_graph_x(a + sp * 0.6);
                                self.graph_cursor_b = Some(x);
                            }
                            self.graph_active_cursor = 1;
                        } else {
                            self.graph_cursor_b = None;
                            self.graph_active_cursor = 1;
                        }
                    }
                    if (self.graph_cursor_a.is_some() || self.graph_cursor_b.is_some())
                        && ghost_btn(ui, "清除光标").clicked()
                    {
                        self.graph_cursor_a = None;
                        self.graph_cursor_b = None;
                        self.graph_active_cursor = 1;
                    }
                });
            });

        // ---- left signal pane ----
        let mut toggle_hidden: Option<SignalKey> = None;
        let mut remove_key: Option<SignalKey> = None;
        let mut set_x: Option<Option<SignalKey>> = None;
        let mut open_add = false;
        let mut clear_all = false;
        let mut fit_signal = false;
        let mut sample_set: Option<(SignalKey, SampleStyle)> = None;
        let mut sample_all: Option<SampleStyle> = None;
        let mut lw_set: Option<(SignalKey, Option<f32>)> = None;
        let mut cols_action: Option<GraphCols> = None;
        let keys: Vec<SignalKey> = self.selected_signals.clone();
        let pane_w = ui.available_width();
        let left_default = (pane_w * 0.38).clamp(160.0, 350.0);
        let left_max = (pane_w * 0.5).clamp(150.0, 350.0);
        egui::Panel::left("graph_signals")
            .resizable(true)
            .default_size(left_default)
            .min_size(140.0)
            .max_size(left_max)
            .frame(
                egui::Frame::new()
                    .fill(panel_bg())
                    .inner_margin(Margin::same(8)),
            )
            .show(ui, |ui| {
                let hdr = ui
                    .horizontal(|ui| {
                        ui.label(RichText::new("信号").strong().size(13.5));
                        ui.label(
                            RichText::new(format!("{}", self.selected_signals.len()))
                                .color(weak())
                                .size(11.5),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ghost_btn_colored(ui, "+ 添加", accent())
                                .on_hover_text("Add Signals：添加信号到 Graphics")
                                .clicked()
                            {
                                open_add = true;
                            }
                        });
                    })
                    .response;
                let _ = hdr.context_menu(|ui| {
                    if ui.button("Add Signals…（添加信号）").clicked() {
                        open_add = true;
                        ui.close();
                    }
                    if ui.button("Remove All（移除全部信号）").clicked() {
                        clear_all = true;
                        ui.close();
                    }
                    ui.separator();
                    let mut gc = self.graph_cols;
                    let mut changed = false;
                    ui.menu_button("列显示 Column Chooser", |ui| {
                        changed |= ui.checkbox(&mut gc.hex, "Hex").changed();
                        changed |= ui.checkbox(&mut gc.bin, "Bin").changed();
                        changed |= ui
                            .checkbox(&mut gc.dy, "dy（最近两次采样差）")
                            .changed();
                        changed |= ui.checkbox(&mut gc.min, "最小 Min").changed();
                        changed |= ui.checkbox(&mut gc.max, "最大 Max").changed();
                    });
                    if changed {
                        cols_action = Some(gc);
                    }
                });
                ui.add_space(2.0);
                if keys.is_empty() {
                    let hint = ui
                        .add(
                            egui::Label::new(
                                RichText::new(
                                    "右键此处 → Add Signals…\n或点击“+ 添加”选择信号",
                                )
                                .color(weak())
                                .size(11.5),
                            )
                            .wrap(),
                        )
                        .interact(Sense::click());
                    hint.context_menu(|ui| {
                        if ui.button("Add Signals…（添加信号）").clicked() {
                            open_add = true;
                            ui.close();
                        }
                    });
                }
                let mode = match &self.graph_x_signal {
                    Some(k) => format!("XY 模式 X={}", truncate(&k.sig_name, 14)),
                    None => "时间模式".to_string(),
                };
                let vis_n = self
                    .selected_signals
                    .iter()
                    .filter(|k| {
                        !self.graph_hidden.contains(*k)
                            && self.graph_x_signal.as_ref() != Some(*k)
                    })
                    .count();
                let footer_texts = [
                    format!(
                        "{mode} · 绘制 {vis_n}/{} 个信号",
                        self.selected_signals.len()
                    ),
                    "当前=光标/鼠标处或末值；最小/最大=整段日志范围".to_string(),
                    "右键：设为 X 轴 / 采样点 / 线宽 / Fit / 移除".to_string(),
                    "表头右键：Add / Remove All / 列显示 Column Chooser".to_string(),
                ];
                // 子窗口被分屏压矮时底栏会超出面板被硬截断：按剩余高度逐条收入，至少给信号列表留 28px
                let wrap_w = ui.available_width().max(40.0);
                let font = FontId::proportional(10.5);
                let gap = ui.spacing().item_spacing.y;
                let max_footer = (ui.available_height() - 28.0).max(0.0);
                let mut used = 0.0;
                let mut n_show = 0usize;
                for t in &footer_texts {
                    let h = ui
                        .painter()
                        .layout(t.clone(), font.clone(), weak(), wrap_w)
                        .size()
                        .y;
                    let next = if n_show == 0 { 4.0 + h } else { used + gap + h };
                    if next > max_footer {
                        break;
                    }
                    used = next;
                    n_show += 1;
                }
                if n_show > 0 {
                    egui::Panel::bottom(egui::Id::new("graph_sig_footer"))
                        .resizable(false)
                        .frame(egui::Frame::new().inner_margin(Margin::symmetric(0, 2)))
                        .show(ui, |ui| {
                            for text in &footer_texts[..n_show] {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(text).color(weak()).size(10.5),
                                    )
                                    .wrap(),
                                );
                            }
                        });
                }
                egui::ScrollArea::vertical()
                    .id_salt("graph_sig_list")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for key in &keys {
                            let k = key.clone();
                            let color = self.graph_color(&k);
                            let hidden = self.graph_hidden.contains(&k);
                            let is_x = self.graph_x_signal.as_ref() == Some(&k);
                            let row = ui
                                .horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 5.0;
                                    let mut vis = !hidden;
                                    if ui
                                        .checkbox(&mut vis, "")
                                        .on_hover_text("显示/隐藏该信号曲线")
                                        .changed()
                                    {
                                        toggle_hidden = Some(k.clone());
                                    }
                                    let (sw, _) = ui.allocate_exact_size(
                                        egui::vec2(10.0, 10.0),
                                        Sense::hover(),
                                    );
                                    ui.painter().rect_filled(
                                        sw,
                                        CornerRadius::same(1),
                                        color,
                                    );
                                    let rem = ui.available_width().max(0.0);
                                    let msg_str = truncate(&k.msg_name, 12);
                                    let msg_w_full = ui
                                        .painter()
                                        .layout_no_wrap(
                                            msg_str.clone(),
                                            FontId::proportional(10.0),
                                            weak(),
                                        )
                                        .size()
                                        .x;
                                    let show_msg = rem >= 150.0;
                                    let msg_w = if show_msg {
                                        msg_w_full.min(76.0).min((rem * 0.32).max(28.0))
                                    } else {
                                        0.0
                                    };
                                    let isx_w = if is_x { 32.0 } else { 0.0 };
                                    let right_w =
                                        24.0 + if show_msg { 5.0 + msg_w } else { 0.0 };
                                    let name_w = (rem - right_w - isx_w - 2.0).max(24.0);
                                    ui.add_sized(
                                        egui::vec2(name_w, 18.0),
                                        egui::Label::new(
                                            RichText::new(truncate(&k.sig_name, 30))
                                                .size(12.0)
                                                .color(if hidden { weak() } else { fg() }),
                                        )
                                        .truncate(),
                                    );
                                    if is_x {
                                        ui.label(
                                            RichText::new("X轴")
                                                .size(10.0)
                                                .color(accent())
                                                .strong(),
                                        );
                                    }
                                    ui.with_layout(
                                        Layout::right_to_left(Align::Center),
                                        |ui| {
                                            if mini_btn(ui, "×", pal().dim)
                                                .on_hover_text("移除信号")
                                                .clicked()
                                            {
                                                remove_key = Some(k.clone());
                                            }
                                            if show_msg {
                                                ui.allocate_ui_with_layout(
                                                    egui::vec2(msg_w, 16.0),
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new(msg_str)
                                                                    .color(weak())
                                                                    .size(10.0),
                                                            )
                                                            .truncate(),
                                                        );
                                                    },
                                                );
                                            }
                                        },
                                    );
                                })
                                .response;
                            let cur_style = self
                                .graph_samples
                                .get(&k)
                                .copied()
                                .unwrap_or_default();
                            let cur_lw = self.graph_line_widths.get(&k).copied();
                            let global_lw = self.graph_line_width;
                            row.context_menu(|ui| {
                                if ui
                                    .button("设为 X 轴（Signal as X-Axes）")
                                    .clicked()
                                {
                                    set_x = Some(Some(k.clone()));
                                    ui.close();
                                }
                                if ui.button("X 轴恢复为时间").clicked() {
                                    set_x = Some(None);
                                    ui.close();
                                }
                                if ui.button("Fit Signal（清除缩放）").clicked() {
                                    fit_signal = true;
                                    ui.close();
                                }
                                ui.separator();
                                ui.menu_button("采样点样式 Samples", |ui| {
                                    for (st, name) in [
                                        (SampleStyle::None, "无 None"),
                                        (SampleStyle::Square, "方块 Square"),
                                        (SampleStyle::Circle, "圆点 Circle"),
                                    ] {
                                        if ui.radio(cur_style == st, name).clicked() {
                                            sample_set = Some((k.clone(), st));
                                            ui.close();
                                        }
                                    }
                                    ui.separator();
                                    for (st, name) in [
                                        (SampleStyle::None, "全部信号 → 无 None"),
                                        (SampleStyle::Square, "全部信号 → 方块 Square"),
                                        (SampleStyle::Circle, "全部信号 → 圆点 Circle"),
                                    ] {
                                        if ui.button(name).clicked() {
                                            sample_all = Some(st);
                                            ui.close();
                                        }
                                    }
                                });
                                ui.menu_button("曲线线宽 Line Width", |ui| {
                                    if ui
                                        .radio(
                                            cur_lw.is_none(),
                                            format!("跟随全局（{global_lw:.2} px）"),
                                        )
                                        .clicked()
                                    {
                                        lw_set = Some((k.clone(), None));
                                        ui.close();
                                    }
                                    ui.separator();
                                    for w in [1.0f32, 1.5, 2.0, 3.0, 4.0, 5.0] {
                                        let is_cur = cur_lw
                                            .map(|x| (x - w).abs() < 0.01)
                                            .unwrap_or(false);
                                        if ui.radio(is_cur, format!("{w:.1} px")).clicked()
                                        {
                                            lw_set = Some((k.clone(), Some(w)));
                                            ui.close();
                                        }
                                    }
                                });
                                ui.separator();
                                if ui.button("移除信号").clicked() {
                                    remove_key = Some(k.clone());
                                    ui.close();
                                }
                            });
                            let cur = self.graph_current_value(&k);
                            let unit = self
                                .graph_units
                                .get(&k)
                                .map(|u| u.as_str())
                                .unwrap_or("");
                            let gc = self.graph_cols;
                            let mut parts: Vec<String> = Vec::new();
                            match cur {
                                Some(v) => {
                                    parts.push(format!("当前 {v:.3}"));
                                    if gc.hex {
                                        parts.push(format!("Hex {}", fmt_phys_hex(v)));
                                    }
                                    if gc.bin {
                                        parts.push(format!("Bin {}", fmt_phys_bin(v)));
                                    }
                                }
                                None => {
                                    parts.push("当前 —".to_string());
                                    if gc.hex {
                                        parts.push("Hex —".to_string());
                                    }
                                    if gc.bin {
                                        parts.push("Bin —".to_string());
                                    }
                                }
                            }
                            if gc.dy {
                                let dy = self.series.get(&k).and_then(|pts| {
                                    let n = pts.len();
                                    if n >= 2 {
                                        Some(pts[n - 1].1 - pts[n - 2].1)
                                    } else {
                                        None
                                    }
                                });
                                parts.push(match dy {
                                    Some(d) => format!("dy {d:+.3}"),
                                    None => "dy —".to_string(),
                                });
                            }
                            match self.series_range.get(&k) {
                                Some(&(vmin, vmax, _, _)) => {
                                    if gc.min {
                                        parts.push(format!("最小 {vmin:.3}"));
                                    }
                                    if gc.max {
                                        parts.push(format!("最大 {vmax:.3}"));
                                    }
                                }
                                None => {
                                    if gc.min {
                                        parts.push("最小 —".to_string());
                                    }
                                    if gc.max {
                                        parts.push("最大 —".to_string());
                                    }
                                }
                            }
                            if !unit.is_empty() {
                                parts.push(unit.to_string());
                            }
                            let stat = parts.join("   ");
                            ui.horizontal(|ui| {
                                ui.add_space(20.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(stat)
                                            .monospace()
                                            .size(10.5)
                                            .color(if hidden { weak() } else { dim() }),
                                    )
                                    .wrap(),
                                );
                            });
                            ui.add_space(2.0);
                        }
                    });
            });

        if open_add {
            self.graph_add_dialog = true;
        }
        if let Some((k, st)) = sample_set {
            if st == SampleStyle::None {
                self.graph_samples.remove(&k);
            } else {
                self.graph_samples.insert(k, st);
            }
            self.save_settings();
        }
        if let Some(st) = sample_all {
            for k in &self.selected_signals {
                if st == SampleStyle::None {
                    self.graph_samples.remove(k);
                } else {
                    self.graph_samples.insert(k.clone(), st);
                }
            }
            self.save_settings();
        }
        if let Some((k, w)) = lw_set {
            match w {
                Some(w) => {
                    self.graph_line_widths.insert(k, w.clamp(0.5, 6.0));
                }
                None => {
                    self.graph_line_widths.remove(&k);
                }
            }
            self.save_settings();
        }
        if let Some(gc) = cols_action {
            self.graph_cols = gc;
            self.save_settings();
        }
        if let Some(k) = toggle_hidden {
            if !self.graph_hidden.remove(&k) {
                self.graph_hidden.insert(k);
            }
        }
        if let Some(k) = remove_key {
            self.graph_remove_signal(&k);
        }
        if let Some(v) = set_x {
            if self.graph_x_signal != v {
                self.graph_clear_views();
                self.graph_cursor_a = None;
                self.graph_cursor_b = None;
            }
            self.graph_x_signal = v;
        }
        if fit_signal {
            self.graph_clear_views();
        }
        if clear_all {
            self.selected_signals.clear();
            self.graph_hidden.clear();
            self.graph_x_signal = None;
            self.graph_signal_axes.clear();
            self.graph_clear_views();
            self.graph_cursor_a = None;
            self.graph_cursor_b = None;
            self.graph_diff = false;
            self.series_dirty = true;
        }

        // ---- Save Graph Config dialog ----
        if self.show_graph_cfg_save {
            let mut open = true;
            let mut do_save = false;
            let mut do_cancel = false;
            egui::Window::new("保存信号配置")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ui.ctx(), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "将当前 {} 个信号及 X 轴设置保存为配置，下次选择即可直接加载所需信号",
                            self.selected_signals.len()
                        ))
                        .color(weak())
                        .size(11.5),
                    );
                    ui.add_space(4.0);
                    ui.label(RichText::new("配置名称").color(weak()).size(12.0));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.graph_cfg_name_edit)
                            .desired_width(240.0)
                            .hint_text("例如: 电机转速"),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if flat_btn(ui, "保存", true).clicked() {
                            do_save = true;
                        }
                        if flat_btn(ui, "取消", false).clicked() {
                            do_cancel = true;
                        }
                    });
                });
            if do_save {
                let name = self.graph_cfg_name_edit.trim().to_string();
                let name = if name.is_empty() {
                    "未命名配置".to_string()
                } else {
                    name
                };
                let cfg = GraphConfig {
                    name: name.clone(),
                    signals: self.selected_signals.clone(),
                    x_signal: self.graph_x_signal.clone(),
                    samples: self.current_graph_samples(),
                };
                self.graph_configs.retain(|c| c.name != name);
                self.graph_configs.push(cfg);
                self.graph_config_name = name;
                self.persist_graph_configs_change();
                self.show_graph_cfg_save = false;
            } else if do_cancel || !open {
                self.show_graph_cfg_save = false;
            }
        }

        // ---- Add Signals dialog ----
        if self.graph_add_dialog {
            let mut open = true;
            let mut add_key: Option<SignalKey> = None;
            let mut filter_changed = false;
            let catalog = &self.catalog;
            let visible = self.catalog_visible.clone();
            let filter = &mut self.catalog_filter;
            let selected: HashSet<SignalKey> =
                self.selected_signals.iter().cloned().collect();
            egui::Window::new("添加信号 (Add Signals)")
                .order(egui::Order::Foreground)
                .open(&mut open)
                .default_size([480.0, 470.0])
                .collapsible(false)
                .resizable(true)
                .show(ui.ctx(), |ui| {
                    if ui
                        .add(
                            egui::TextEdit::singleline(filter)
                                .hint_text("搜索信号 / 描述 / 报文名 / 总线")
                                .desired_width(f32::INFINITY),
                        )
                        .changed()
                    {
                        filter_changed = true;
                    }
                    ui.label(
                        RichText::new(format!(
                            "共 {} 个信号（匹配 {} 个）· 点击 + 添加到 Graphics",
                            catalog.len(),
                            visible.len()
                        ))
                        .color(weak())
                        .size(11.0),
                    );
                    let mut clicked: Option<SignalKey> = None;
                    egui::ScrollArea::vertical()
                        .id_salt("graph_add_scroll")
                        .auto_shrink([false, false])
                        .show_rows(ui, 22.0, visible.len(), |ui, range| {
                            for vi in range {
                                let info = &catalog[visible[vi]];
                                let already = selected.contains(&info.key);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let mark = if already { "已" } else { "+" };
                                    if ui
                                        .add_enabled(!already, egui::Button::new(mark))
                                        .clicked()
                                    {
                                        clicked = Some(info.key.clone());
                                    }
                                    let unit = if info.unit.is_empty() {
                                        String::new()
                                    } else {
                                        format!(" ({})", info.unit)
                                    };
                                    let label = format!(
                                        "[{}] {} :: {}{}",
                                        info.bus_name,
                                        info.key.msg_name,
                                        info.key.sig_name,
                                        unit
                                    );
                                    ui.label(
                                        RichText::new(label).size(12.0).color(if already {
                                            weak()
                                        } else {
                                            fg()
                                        }),
                                    );
                                    if !info.sig_comment.is_empty() {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(format!("— {}", info.sig_comment))
                                                    .size(11.0)
                                                    .color(weak()),
                                            )
                                            .truncate(),
                                        )
                                        .on_hover_text(&info.sig_comment);
                                    }
                                });
                            }
                        });
                    if let Some(k) = clicked {
                        add_key = Some(k);
                    }
                });
            if filter_changed {
                self.rebuild_catalog_visible();
            }
            if let Some(k) = add_key {
                self.graph_add_signal(k);
            }
            if !open {
                self.graph_add_dialog = false;
            }
        }

        // ---- Graphics axis & display settings popup ----
        if self.show_graph_display {
            let mut open = true;
            egui::Window::new("图形与坐标轴设置")
                .open(&mut open)
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(true)
                .default_size([520.0, 660.0])
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ui.ctx(), |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("graph_display_scroll")
                        .auto_shrink([false, true])
                        .max_height(600.0)
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("全局设置")
                                    .strong()
                                    .color(accent())
                                    .size(13.0),
                            );
                            ui.add_space(2.0);
                            let mut global_changed = false;
                            global_changed |= ui
                                .checkbox(&mut self.graph_show_grid, "显示网格线")
                                .changed();
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("坐标轴模式").color(weak()).size(12.0));
                                let mut sep = self.graph_y_separate;
                                if ui
                                    .selectable_label(!sep, "共用 X/Y 轴（共同设置）")
                                    .clicked()
                                {
                                    sep = false;
                                }
                                if ui
                                    .selectable_label(sep, "独立子图（每信号单独设置）")
                                    .on_hover_text("每个信号一个上下排列的子图，拥有独立的 X/Y 轴；X 轴默认全局缩放，也可切换为各子图单独缩放")
                                    .clicked()
                                {
                                    sep = true;
                                }
                                if sep != self.graph_y_separate {
                                    self.graph_y_separate = sep;
                                    self.graph_drag_signal = None;
                                    global_changed = true;
                                    self.graph_axis_dlg_target = None;
                                    self.reload_graph_axis_dlg();
                                }
                            });
                            if self.graph_y_separate {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("X 轴缩放").color(weak()).size(12.0),
                                    );
                                    let mut per_sub = self.graph_x_per_subplot;
                                    if ui
                                        .selectable_label(!per_sub, "全局缩放（所有子图联动）")
                                        .on_hover_text("所有子图共享同一个 X 轴时间窗口，滚轮/拖动任意子图会同步全部子图")
                                        .clicked()
                                    {
                                        per_sub = false;
                                    }
                                    if ui
                                        .selectable_label(per_sub, "每个子图单独缩放")
                                        .on_hover_text("每个子图的 X 轴可各自独立缩放与拖动")
                                        .clicked()
                                    {
                                        per_sub = true;
                                    }
                                    if per_sub != self.graph_x_per_subplot {
                                        self.graph_x_per_subplot = per_sub;
                                        self.graph_zoom = None;
                                        self.graph_sig_zoom.clear();
                                        self.graph_drag_signal = None;
                                        global_changed = true;
                                    }
                                });
                            }
                            if self.graph_x_signal.is_none() {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("时间轴格式").color(weak()).size(12.0));
                                    let mut tf = self.time_format;
                                    egui::ComboBox::from_id_salt("graph_dlg_time_format")
                                        .width(150.0)
                                        .selected_text(tf.label())
                                        .show_ui(ui, |ui| {
                                            for opt in
                                                [TimeFormat::Relative, TimeFormat::Absolute]
                                            {
                                                ui.selectable_value(&mut tf, opt, opt.label());
                                            }
                                        });
                                    if tf != self.time_format {
                                        self.time_format = tf;
                                        global_changed = true;
                                    }
                                });
                            } else {
                                ui.label(
                                    RichText::new("当前 X 轴使用信号值（XY 模式），时间格式仅对时间轴生效")
                                        .color(weak())
                                        .size(11.0),
                                );
                            }
                            ui.add_space(4.0);
                            egui::Grid::new("graph_dlg_global_style")
                                .num_columns(2)
                                .spacing([10.0, 4.0])
                                .show(ui, |ui| {
                                    ui.label(RichText::new("图形字号").color(weak()).size(11.5));
                                    global_changed |= ui
                                        .add(
                                            egui::Slider::new(&mut self.graph_axis_font, 8.0..=24.0)
                                                .step_by(0.5)
                                                .fixed_decimals(1),
                                        )
                                        .changed();
                                    ui.end_row();
                                    ui.label(RichText::new("图例字号").color(weak()).size(11.5));
                                    global_changed |= ui
                                        .add(
                                            egui::Slider::new(
                                                &mut self.graph_legend_font,
                                                8.0..=24.0,
                                            )
                                            .step_by(0.5)
                                            .fixed_decimals(1),
                                        )
                                        .changed();
                                    ui.end_row();
                                    ui.label(
                                        RichText::new("曲线线宽").color(weak()).size(11.5),
                                    );
                                    global_changed |= ui
                                        .add(
                                            egui::Slider::new(
                                                &mut self.graph_line_width,
                                                0.5..=5.0,
                                            )
                                            .step_by(0.25)
                                            .fixed_decimals(2),
                                        )
                                        .changed();
                                    ui.end_row();
                                });
                            ui.add_space(6.0);
                            ui.separator();

                            let target: Option<SignalKey> = if self.graph_y_separate {
                                let candidates: Vec<SignalKey> = self
                                    .selected_signals
                                    .iter()
                                    .filter(|k| self.graph_x_signal.as_ref() != Some(*k))
                                    .cloned()
                                    .collect();
                                let cur = self.graph_axis_dlg_target_for();
                                if cur != self.graph_axis_dlg_target {
                                    self.graph_axis_dlg_target = cur.clone();
                                    let pair = cur
                                        .as_ref()
                                        .map(|k| self.graph_axis_pair(k))
                                        .unwrap_or_default();
                                    self.graph_axis_dlg_x =
                                        AxisDraft::from_format(&pair.x);
                                    self.graph_axis_dlg_y =
                                        AxisDraft::from_format(&pair.y);
                                    self.graph_axis_dlg_error.clear();
                                }
                                ui.label(
                                    RichText::new("独立子图设置")
                                        .strong()
                                        .color(accent())
                                        .size(13.0),
                                );
                                if candidates.is_empty() {
                                    ui.label(
                                        RichText::new("请先在左侧添加信号，再为各信号单独设置坐标轴")
                                            .color(weak())
                                            .size(11.5),
                                    );
                                } else {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("选择信号").color(weak()).size(12.0),
                                        );
                                        let label = cur
                                            .as_ref()
                                            .map(|k| {
                                                format!(
                                                    "{} :: {}",
                                                    k.msg_name, k.sig_name
                                                )
                                            })
                                            .unwrap_or_else(|| "选择信号".to_string());
                                        let mut picked: Option<SignalKey> = None;
                                        egui::ComboBox::from_id_salt("graph_dlg_sig_pick")
                                            .width(300.0)
                                            .selected_text(truncate(&label, 38))
                                            .show_ui(ui, |ui| {
                                                for k in &candidates {
                                                    let on = cur.as_ref() == Some(k);
                                                    if ui
                                                        .selectable_label(
                                                            on,
                                                            format!(
                                                                "{} :: {}",
                                                                k.msg_name, k.sig_name
                                                            ),
                                                        )
                                                        .clicked()
                                                    {
                                                        picked = Some(k.clone());
                                                    }
                                                }
                                            });
                                        if let Some(k) = picked {
                                            self.graph_axis_dlg_target = Some(k);
                                            self.reload_graph_axis_dlg();
                                        }
                                    });
                                }
                                self.graph_axis_dlg_target_for()
                            } else {
                                self.graph_axis_dlg_target = None;
                                ui.label(
                                    RichText::new("共用 X/Y 轴设置")
                                        .strong()
                                        .color(accent())
                                        .size(13.0),
                                );
                                None
                            };

                            let x_axis_title = if self.graph_x_signal.is_none() {
                                "X 轴（时间）"
                            } else {
                                "X 轴（信号值）"
                            };
                            let mut x_changed = false;
                            let mut y_changed = false;
                            let mut reset_x = false;
                            let mut reset_y = false;

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(x_axis_title)
                                        .strong()
                                        .size(12.5)
                                        .color(fg()),
                                );
                                if ui
                                    .small_button("恢复本轴自动")
                                    .on_hover_text("清空本轴最小值/最大值/刻度/小数位设置")
                                    .clicked()
                                {
                                    reset_x = true;
                                }
                            });
                            x_changed |= axis_editor_ui(
                                ui,
                                "graph_dlg_x",
                                &mut self.graph_axis_dlg_x,
                            );
                            if reset_x {
                                self.graph_axis_dlg_x = AxisDraft::default();
                            }

                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Y 轴")
                                        .strong()
                                        .size(12.5)
                                        .color(fg()),
                                );
                                if ui
                                    .small_button("恢复本轴自动")
                                    .on_hover_text("清空本轴最小值/最大值/刻度/小数位设置")
                                    .clicked()
                                {
                                    reset_y = true;
                                }
                            });
                            y_changed |= axis_editor_ui(
                                ui,
                                "graph_dlg_y",
                                &mut self.graph_axis_dlg_y,
                            );
                            if reset_y {
                                self.graph_axis_dlg_y = AxisDraft::default();
                            }

                            if x_changed || reset_x {
                                let res = self.graph_axis_dlg_x.parse("X");
                                match res {
                                    Ok(fmt) => {
                                        self.commit_graph_axis_format(
                                            target.as_ref(),
                                            Some(fmt),
                                            None,
                                        );
                                        if self.graph_axis_dlg_error.starts_with("X轴") {
                                            self.graph_axis_dlg_error.clear();
                                        }
                                    }
                                    Err(e) => self.graph_axis_dlg_error = e,
                                }
                            }
                            if y_changed || reset_y {
                                let res = self.graph_axis_dlg_y.parse("Y");
                                match res {
                                    Ok(fmt) => {
                                        self.commit_graph_axis_format(
                                            target.as_ref(),
                                            None,
                                            Some(fmt),
                                        );
                                        if self.graph_axis_dlg_error.starts_with("Y轴") {
                                            self.graph_axis_dlg_error.clear();
                                        }
                                    }
                                    Err(e) => self.graph_axis_dlg_error = e,
                                }
                            }

                            if !self.graph_axis_dlg_error.is_empty() {
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(&self.graph_axis_dlg_error)
                                        .color(err_red())
                                        .size(11.5),
                                );
                            }
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(
                                    "留空 = 自动；大/小刻度间隔为相邻刻度数值差；小数位影响坐标轴刻度与读数显示。修改立即生效并写入设置。",
                                )
                                .color(weak())
                                .size(10.5),
                            );

                            if global_changed {
                                self.graph_axis_font = self.graph_axis_font.clamp(8.0, 24.0);
                                self.graph_legend_font =
                                    self.graph_legend_font.clamp(8.0, 24.0);
                                self.graph_line_width =
                                    self.graph_line_width.clamp(0.5, 6.0);
                                self.save_settings();
                            }
                        });
                });
            if !open {
                self.show_graph_display = false;
            }
        }

        // ---- Graphics export CSV dialog ----
        if self.graph_export_dialog {
            let mut open = true;
            let mut do_export = false;
            let mut close_btn = false;
            let keys: Vec<SignalKey> = self.selected_signals.clone();
            let x_key = self.graph_x_signal.clone();
            egui::Window::new("导出数据 (CSV)")
                .open(&mut open)
                .default_size([430.0, 440.0])
                .collapsible(false)
                .resizable(true)
                .show(ui.ctx(), |ui| {
                    ui.label(
                        RichText::new("宽表：时间列 + 各信号列，按采样时刻并集并保持上一值；数值为物理值")
                            .color(weak())
                            .size(11.0),
                    );
                    egui::ScrollArea::vertical()
                        .id_salt("graph_export_list")
                        .max_height(180.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if keys.is_empty() {
                                ui.label(RichText::new("当前没有信号").color(weak()).size(11.5));
                            }
                            for k in &keys {
                                let is_x = x_key.as_ref() == Some(k);
                                let hidden = self.graph_hidden.contains(k);
                                let mut on = self.graph_export_sel.contains(k);
                                let label = format!("{} :: {}", k.msg_name, k.sig_name);
                                let color = if hidden || is_x { weak() } else { fg() };
                                let resp = ui.checkbox(
                                    &mut on,
                                    RichText::new(label).size(12.0).color(color),
                                );
                                let resp = if is_x {
                                    resp.on_hover_text("X 轴信号：XY 模式下作为首列导出")
                                } else if hidden {
                                    resp.on_hover_text("当前隐藏在图中，仍可勾选导出")
                                } else {
                                    resp
                                };
                                if resp.changed() {
                                    if on {
                                        self.graph_export_sel.insert(k.clone());
                                    } else {
                                        self.graph_export_sel.remove(k);
                                    }
                                }
                            }
                        });
                    ui.separator();
                    ui.label(RichText::new("时间范围").color(weak()).size(11.5));
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut self.graph_export_range, 0, "全部时间");
                        ui.radio_value(&mut self.graph_export_range, 1, "当前视图");
                    });
                    ui.separator();
                    ui.label(RichText::new("保存路径（CSV）").color(weak()).size(11.5));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.graph_export_path)
                                .desired_width(290.0),
                        );
                        if mini_btn(ui, "选择…", accent()).clicked() {
                            let fname = std::path::Path::new(self.graph_export_path.trim())
                                .file_name()
                                .map(|s| s.to_string_lossy().to_string())
                                .unwrap_or_else(|| "graph_export.csv".to_string());
                            if let Some(p) = rfd::FileDialog::new()
                                .add_filter("CSV", &["csv"])
                                .set_file_name(&fname)
                                .save_file()
                            {
                                self.graph_export_path = p.to_string_lossy().to_string();
                            }
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let can = !self.graph_export_sel.is_empty()
                            && !self.graph_export_path.trim().is_empty();
                        if ui.add_enabled(can, egui::Button::new("导出")).clicked() {
                            do_export = true;
                        }
                        if flat_btn(ui, "关闭", false).clicked() {
                            close_btn = true;
                        }
                    });
                    if !self.graph_export_msg.is_empty() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(&self.graph_export_msg).color(warn()).size(11.5));
                    }
                });
            if do_export {
                match self.export_graph_csv() {
                    Ok(msg) => {
                        self.status = msg.clone();
                        self.graph_export_msg = msg;
                        self.graph_export_dialog = false;
                    }
                    Err(e) => {
                        self.graph_export_msg = format!("导出失败：{e}");
                    }
                }
            }
            if !open || close_btn {
                self.graph_export_dialog = false;
            }
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(bg()).inner_margin(Margin::same(0)))
            .show(ui, |ui| {
                self.plot_ui(ui);
            });
    }

    fn plot_ui(&mut self, ui: &mut egui::Ui) {
        // 不能再给绘图区设高度下限：egui 窗口会被内容最小高度撑大，窄矮窗格里会压到相邻窗口
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), ui.available_height().max(1.0)),
            Sense::click_and_drag(),
        );
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, CornerRadius::same(0), graph_bg());

        let visible: Vec<SignalKey> = self
            .selected_signals
            .iter()
            .filter(|k| {
                !self.graph_hidden.contains(*k)
                    && self.graph_x_signal.as_ref() != Some(*k)
            })
            .cloned()
            .collect();
        let x_key = self.graph_x_signal.clone();
        let axis_fs = self.graph_axis_font.clamp(8.0, 24.0);
        let legend_fs = self.graph_legend_font.clamp(8.0, 24.0);
        let axis_scale = axis_fs / 10.5;
        let xy = x_key
            .as_ref()
            .map(|k| self.series.get(k).map(|p| !p.is_empty()).unwrap_or(false))
            .unwrap_or(false);
        let abs_origin: Option<f64> =
            if self.time_format == TimeFormat::Absolute && !xy {
                self.log.as_ref().and_then(|l| match l.base_unix {
                    Some(b) if b.abs() > 1.0e8 => Some(b + l.t0),
                    _ => None,
                })
            } else {
                None
            };

        if self.graph_y_separate && !visible.is_empty() {
            self.plot_ui_independent(
                ui,
                rect,
                &response,
                &visible,
                x_key.clone(),
                xy,
                abs_origin,
                axis_fs,
                legend_fs,
            );
            return;
        }
        ensure_graph_snap(
            &mut self.graph_snap,
            self.series_ver,
            &self.series,
            &visible,
            xy,
            x_key.as_ref(),
        );
        self.snap_existing_cursors();

        let x_axis = self.graph_axis_x;
        let y_axis = self.graph_axis_y;
        let show_grid = self.graph_show_grid;
        let (full_lo, full_hi) = self.graph_full_range();

        let left_gutter = (18.0 + 86.0 * axis_scale).min(rect.width() * 0.45);
        let margin_r = 14.0;
        let margin_t = (30.0 * axis_scale).max(24.0);
        let margin_b = if abs_origin.is_some() {
            axis_fs * 1.9 + 28.0
        } else {
            axis_fs * 1.6 + 20.0
        };
        let plot_rect = egui::Rect::from_min_max(
            egui::pos2(rect.left() + left_gutter, rect.top() + margin_t),
            egui::pos2(
                (rect.right() - margin_r).max(rect.left() + left_gutter + 40.0),
                (rect.bottom() - margin_b).max(rect.top() + margin_t + 40.0),
            ),
        );
        let plot_w = plot_rect.width().max(1.0);
        let plot_h = plot_rect.height().max(1.0);

        // ---- interaction: zoom / pan / cursors ----
        let (vx0, vx1) =
            clamp_x_view((full_lo, full_hi), self.graph_zoom);
        let hover_pos = response.hover_pos();
        let pointer = hover_pos.filter(|p| plot_rect.contains(*p));
        let readout_rect = egui::Rect::from_min_size(
            plot_rect.min + self.graph_readout_pos,
            self.graph_readout_size,
        );
        let hover_readout = self.graph_readout_visible
            && self.graph_readout_size.x > 1.0
            && hover_pos
                .map(|p| readout_rect.contains(p))
                .unwrap_or(false);
        if self.graph_drag_readout {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if hover_readout {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        let in_left_gutter = hover_pos.filter(|p| {
            p.y >= plot_rect.top()
                && p.y <= plot_rect.bottom()
                && p.x < plot_rect.left()
                && p.x >= rect.left()
        });
        let ctrl_down = ui.input(|i| i.modifiers.ctrl);
        if response.double_clicked() && !hover_readout && pointer.is_some() {
            self.graph_zoom = None;
            self.graph_y_scale = 1.0;
            self.graph_y_pan = 0.0;
        }
        let y_mode = in_left_gutter.is_some() || (pointer.is_some() && ctrl_down);
        if y_mode {
            if let Some(p) = hover_pos {
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll.abs() > 0.5 {
                    let ys = self.graph_y_scale.max(0.25);
                    let ns = if scroll > 0.0 {
                        (ys * 1.15).min(200.0)
                    } else {
                        ys / 1.15
                    }
                    .clamp(0.25, 200.0);
                    let pfrac = (1.0 - (p.y - plot_rect.top()) / plot_h)
                        .clamp(0.0, 1.0) as f64;
                    let f_at = self.graph_y_pan + (pfrac - 0.5) / ys;
                    let half = 0.5 / ns;
                    let cmin = half.min(0.5);
                    let cmax = (1.0 - half).max(0.5);
                    let npan = (f_at - (pfrac - 0.5) / ns).clamp(cmin, cmax);
                    self.graph_y_scale = ns;
                    self.graph_y_pan = npan;
                }
            }
        } else if let Some(p) = pointer {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.5 {
                let frac = ((p.x - plot_rect.left()) / plot_w) as f64;
                let factor = if scroll > 0.0 { 0.85 } else { 1.0 / 0.85 };
                self.graph_zoom = zoom_x_view_at(
                    (full_lo, full_hi),
                    (vx0, vx1),
                    frac,
                    factor,
                );
            }
        }
        if response.drag_started() {
            ui.memory_mut(|m| m.request_focus(response.id));
            self.graph_drag_cursor = 0;
            self.graph_drag_readout = false;
            let origin = ui
                .input(|i| i.pointer.press_origin())
                .or_else(|| pointer);
            let origin_in_gutter = origin
                .map(|p| {
                    p.y >= plot_rect.top()
                        && p.y <= plot_rect.bottom()
                        && p.x < plot_rect.left()
                        && p.x >= rect.left()
                })
                .unwrap_or(false);
            if origin
                .map(|p| readout_rect.contains(p))
                .unwrap_or(false)
            {
                self.graph_drag_readout = true;
            } else if origin_in_gutter {
                self.graph_drag_cursor = 3;
            } else if let Some(p) = origin {
                if p.x >= plot_rect.left()
                    && p.x <= plot_rect.right()
                    && p.y >= plot_rect.top()
                    && p.y <= plot_rect.bottom()
                {
                    let dist = |c: Option<f64>| -> f32 {
                        c.map(|v| {
                            let cx = plot_rect.left()
                                + ((v - vx0) / (vx1 - vx0)) as f32 * plot_w;
                            (cx - p.x).abs()
                        })
                        .unwrap_or(f32::INFINITY)
                    };
                    let da = dist(self.graph_cursor_a);
                    let db = if self.graph_diff {
                        dist(self.graph_cursor_b)
                    } else {
                        f32::INFINITY
                    };
                    if da.min(db) < 7.0 {
                        self.graph_drag_cursor = if da <= db { 1 } else { 2 };
                        self.graph_active_cursor = self.graph_drag_cursor;
                    }
                }
            }
        }
        if response.dragged() {
            let delta = response.drag_delta();
            if self.graph_drag_readout {
                let max_x = (plot_w - self.graph_readout_size.x - 2.0).max(2.0);
                let max_y = (plot_h - self.graph_readout_size.y - 2.0).max(2.0);
                self.graph_readout_pos.x =
                    (self.graph_readout_pos.x + delta.x).clamp(2.0, max_x);
                self.graph_readout_pos.y =
                    (self.graph_readout_pos.y + delta.y).clamp(2.0, max_y);
            } else if self.graph_drag_cursor == 3 {
                let ys = self.graph_y_scale.max(0.25);
                let half = 0.5 / ys;
                let cmin = half.min(0.5);
                let cmax = (1.0 - half).max(0.5);
                self.graph_y_pan = (self.graph_y_pan
                    + delta.y as f64 / plot_h as f64 / ys)
                    .clamp(cmin, cmax);
            } else if self.graph_drag_cursor != 0 {
                if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                    let raw = (vx0
                        + ((p.x - plot_rect.left()) / plot_w) as f64 * (vx1 - vx0))
                        .clamp(full_lo, full_hi);
                    let xv = snap_nearest(&self.graph_snap.vals, raw);
                    if self.graph_drag_cursor == 1 {
                        self.graph_cursor_a = Some(xv);
                        self.graph_active_cursor = 1;
                    } else {
                        self.graph_cursor_b = Some(xv);
                        self.graph_active_cursor = 2;
                    }
                }
            } else if delta.x != 0.0 {
                self.graph_zoom = pan_x_view_by(
                    (full_lo, full_hi),
                    (vx0, vx1),
                    delta.x as f64 / plot_w as f64,
                );
            }
        }
        if response.drag_stopped() {
            self.graph_drag_cursor = 0;
            self.graph_drag_readout = false;
        }
        if response.clicked() {
            ui.memory_mut(|m| m.request_focus(response.id));
            if let Some(p) = response.interact_pointer_pos() {
                if plot_rect.contains(p) && !readout_rect.contains(p) {
                    let raw = (vx0
                        + ((p.x - plot_rect.left()) / plot_w) as f64 * (vx1 - vx0))
                        .clamp(full_lo, full_hi);
                    let xv = snap_nearest(&self.graph_snap.vals, raw);
                    if self.graph_diff {
                        let da = self
                            .graph_cursor_a
                            .map(|v| (v - xv).abs())
                            .unwrap_or(f64::INFINITY);
                        let db = self
                            .graph_cursor_b
                            .map(|v| (v - xv).abs())
                            .unwrap_or(f64::INFINITY);
                        if da <= db {
                            self.graph_cursor_a = Some(xv);
                            self.graph_active_cursor = 1;
                        } else {
                            self.graph_cursor_b = Some(xv);
                            self.graph_active_cursor = 2;
                        }
                    } else {
                        self.graph_cursor_a = Some(xv);
                        self.graph_active_cursor = 1;
                    }
                }
            }
        }
        let (mut vx0, mut vx1) =
            clamp_x_view((full_lo, full_hi), self.graph_zoom);
        let kb_ok = !ui.ctx().text_edit_focused()
            && (response.has_focus() || response.hovered());
        let mut arrow_dir = 0i32;
        if kb_ok {
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft)) {
                arrow_dir = -1;
            } else if ui
                .input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight))
            {
                arrow_dir = 1;
            }
        }
        if arrow_dir != 0 {
            if let Some(nv) = self.step_active_cursor(arrow_dir) {
                if nv < vx0 || nv > vx1 {
                    let span = (vx1 - vx0).max(1e-12);
                    let margin = span * 0.05;
                    let a = if nv < vx0 {
                        nv - margin
                    } else {
                        nv - span + margin
                    };
                    self.graph_zoom = set_x_zoom_result((full_lo, full_hi), a, a + span);
                    let (a, b) = clamp_x_view((full_lo, full_hi), self.graph_zoom);
                    vx0 = a;
                    vx1 = b;
                }
            }
        }
        let view_span = (vx1 - vx0).max(1e-12);
        self.graph_hover_x = pointer.map(|p| {
            let raw = vx0 + ((p.x - plot_rect.left()) / plot_w) as f64 * view_span;
            snap_nearest(&self.graph_snap.vals, raw)
        });

        if visible.is_empty() {
            self.graph_readout_visible = false;
            let galley = painter.layout(
                "在左侧信号栏点击“+ 添加”或右键 Add Signals 添加信号以绘制曲线".to_owned(),
                FontId::proportional(14.0),
                weak(),
                (plot_rect.width() - 16.0).max(60.0),
            );
            painter.galley(
                plot_rect.center() - galley.size() * 0.5,
                galley,
                weak(),
            );
        } else {
            let y_pad = |vmin: f64, vmax: f64| -> (f64, f64) {
                if (vmax - vmin).abs() < 1e-12 {
                    let mid = if vmin.is_finite() { vmin } else { 0.0 };
                    (mid - 1.0, mid + 1.0)
                } else {
                    let p = (vmax - vmin) * 0.08;
                    (vmin - p, vmax + p)
                }
            };
            let mut lo = f64::INFINITY;
            let mut hi = f64::NEG_INFINITY;
            for k in &visible {
                if let Some(r) = self.series_range.get(k) {
                    lo = lo.min(r.0);
                    hi = hi.max(r.1);
                }
            }
            if !lo.is_finite() || !hi.is_finite() {
                lo = 0.0;
                hi = 1.0;
            }
            let (pa, pb) = y_pad(lo, hi);
            let y_base = y_axis.base_range(pa, pb);
            let y_ranges: Vec<(f64, f64)> = vec![y_base; visible.len()];
            let x_of = |x: f64| -> f32 {
                plot_rect.left() + ((x - vx0) / view_span) as f32 * plot_w
            };
            let ys = self.graph_y_scale.max(0.25);
            let half = 0.5 / ys;
            let yc = self
                .graph_y_pan
                .clamp(half.min(0.5), (1.0 - half).max(0.5));
            let y_of_val = |v: f64, ylo: f64, yhi: f64| -> f32 {
                let f = (v - ylo) / (yhi - ylo).max(1e-12);
                let sf = (f - yc) * ys + 0.5;
                plot_rect.bottom() - sf as f32 * plot_h
            };
            // grid + axes (respect configured major/minor ticks and grid toggle)
            let grid = pal().graph_grid;
            let minor_grid = with_alpha(grid, ((grid.a() as f32) * 0.45) as u8);
            let axis_txt = pal().graph_axis_text;
            let x_target = (plot_w
                / (if abs_origin.is_some() { 118.0 } else { 105.0 } * axis_scale))
                .floor()
                .clamp(2.0, 9.0) as f64;
            let (x_major, x_minor, _) = compute_axis_ticks(
                vx0,
                vx1,
                x_axis.major,
                x_axis.minor,
                x_target,
            );
            if show_grid {
                for xv in &x_minor {
                    let x = x_of(*xv);
                    if x > plot_rect.left() + 0.5 && x < plot_rect.right() - 0.5 {
                        painter.line_segment(
                            [
                                egui::pos2(x, plot_rect.top()),
                                egui::pos2(x, plot_rect.bottom()),
                            ],
                            Stroke::new(1.0, minor_grid),
                        );
                    }
                }
                for xv in &x_major {
                    let x = x_of(*xv);
                    if x > plot_rect.left() + 0.5 && x < plot_rect.right() - 0.5 {
                        painter.line_segment(
                            [
                                egui::pos2(x, plot_rect.top()),
                                egui::pos2(x, plot_rect.bottom()),
                            ],
                            Stroke::new(1.0, grid),
                        );
                    }
                }
            }
            for xv in &x_minor {
                let x = x_of(*xv);
                if x >= plot_rect.left() && x <= plot_rect.right() {
                    painter.line_segment(
                        [
                            egui::pos2(x, plot_rect.bottom()),
                            egui::pos2(x, plot_rect.bottom() + 3.0),
                        ],
                        Stroke::new(1.0, border()),
                    );
                }
            }
            for xv in &x_major {
                let x = x_of(*xv);
                if x < plot_rect.left() - 0.5 || x > plot_rect.right() + 0.5 {
                    continue;
                }
                painter.line_segment(
                    [
                        egui::pos2(x, plot_rect.bottom()),
                        egui::pos2(x, plot_rect.bottom() + 6.0),
                    ],
                    Stroke::new(1.0, border()),
                );
                let x_align = if (x - plot_rect.left()).abs() < 18.0 {
                    egui::Align2::LEFT_TOP
                } else if (plot_rect.right() - x).abs() < 18.0 {
                    egui::Align2::RIGHT_TOP
                } else {
                    egui::Align2::CENTER_TOP
                };
                if let Some(origin) = abs_origin {
                    let full = format_unix_abs(origin + *xv);
                    let (date, time) = full.split_once(' ').unwrap_or((full.as_str(), ""));
                    painter.text(
                        egui::pos2(x, plot_rect.bottom() + 8.0),
                        x_align,
                        date,
                        FontId::monospace((axis_fs * 0.9).max(8.0)),
                        axis_txt,
                    );
                    painter.text(
                        egui::pos2(x, plot_rect.bottom() + 8.0 + axis_fs * 1.08),
                        x_align,
                        time,
                        FontId::monospace(axis_fs),
                        axis_txt,
                    );
                } else {
                    let txt = if xy {
                        fmt_axis_num(*xv, x_axis.decimals, 3)
                    } else {
                        let auto_dec = if view_span < 0.01 {
                            5
                        } else if view_span < 1.0 {
                            4
                        } else {
                            2
                        };
                        format!("{}s", fmt_axis_num(*xv, x_axis.decimals, auto_dec))
                    };
                    painter.text(
                        egui::pos2(x, plot_rect.bottom() + 8.0),
                        x_align,
                        txt,
                        FontId::monospace(axis_fs),
                        axis_txt,
                    );
                }
            }

            let (ylo, yhi) = y_ranges.first().copied().unwrap_or((0.0, 1.0));
            let vis_y0 = ylo + (yc - 0.5 / ys) * (yhi - ylo);
            let vis_y1 = ylo + (yc + 0.5 / ys) * (yhi - ylo);
            let (yl_tick, yh_tick) = if vis_y0 <= vis_y1 {
                (vis_y0, vis_y1)
            } else {
                (vis_y1, vis_y0)
            };
            let y_target = (plot_h / (axis_fs * 2.8).max(20.0))
                .floor()
                .clamp(2.0, 8.0) as f64;
            let (y_major, y_minor, _) = compute_axis_ticks(
                yl_tick,
                yh_tick,
                y_axis.major,
                y_axis.minor,
                y_target,
            );
            if show_grid {
                for v in &y_minor {
                    let y = y_of_val(*v, ylo, yhi);
                    if y > plot_rect.top() + 0.5 && y < plot_rect.bottom() - 0.5 {
                        painter.line_segment(
                            [
                                egui::pos2(plot_rect.left(), y),
                                egui::pos2(plot_rect.right(), y),
                            ],
                            Stroke::new(1.0, minor_grid),
                        );
                    }
                }
                for v in &y_major {
                    let y = y_of_val(*v, ylo, yhi);
                    if y > plot_rect.top() + 0.5 && y < plot_rect.bottom() - 0.5 {
                        painter.line_segment(
                            [
                                egui::pos2(plot_rect.left(), y),
                                egui::pos2(plot_rect.right(), y),
                            ],
                            Stroke::new(1.0, grid),
                        );
                    }
                }
            }
            for v in &y_minor {
                let y = y_of_val(*v, ylo, yhi);
                if y >= plot_rect.top() && y <= plot_rect.bottom() {
                    painter.line_segment(
                        [
                            egui::pos2(plot_rect.left() - 3.0, y),
                            egui::pos2(plot_rect.left(), y),
                        ],
                        Stroke::new(1.0, border()),
                    );
                }
            }
            let ax = plot_rect.left() - 6.0;
            for v in &y_major {
                let y = y_of_val(*v, ylo, yhi);
                if y < plot_rect.top() - 1.0 || y > plot_rect.bottom() + 1.0 {
                    continue;
                }
                painter.line_segment(
                    [
                        egui::pos2(plot_rect.left() - 6.0, y),
                        egui::pos2(plot_rect.left(), y),
                    ],
                    Stroke::new(1.0, border()),
                );
                painter.text(
                    egui::pos2(ax, y),
                    egui::Align2::RIGHT_CENTER,
                    fmt_axis_num(*v, y_axis.decimals, 3),
                    FontId::monospace(axis_fs),
                    axis_txt,
                );
            }

            // plot border (left / bottom emphasis)
            painter.line_segment(
                [
                    egui::pos2(plot_rect.left(), plot_rect.top()),
                    egui::pos2(plot_rect.left(), plot_rect.bottom()),
                ],
                Stroke::new(1.0, border()),
            );
            painter.line_segment(
                [
                    egui::pos2(plot_rect.left(), plot_rect.bottom()),
                    egui::pos2(plot_rect.right(), plot_rect.bottom()),
                ],
                Stroke::new(1.0, border()),
            );

            // curves
            let clipped = painter.with_clip_rect(plot_rect);
            let max_pts = (plot_w as usize * 2).max(200);
            let x_series: Option<&Vec<(f64, f64)>> = if xy {
                x_key.as_ref().and_then(|k| self.series.get(k))
            } else {
                None
            };
            for (i, key) in visible.iter().enumerate() {
                let color = self.graph_color(key);
                let Some(pts) = self.series.get(key) else {
                    continue;
                };
                if pts.is_empty() {
                    continue;
                }
                let (ylo, yhi) = y_ranges[i];
                let y_of = |v: f64| -> f32 { y_of_val(v, ylo, yhi) };
                let mut line: Vec<egui::Pos2> = Vec::new();
                if let Some(xs) = x_series {
                    let stride = (pts.len() / max_pts).max(1);
                    let mut j = 0;
                    while j < pts.len() {
                        let (t, v) = pts[j];
                        if v.is_finite() {
                            if let Some(xv) = nearest_value(xs, t) {
                                line.push(egui::pos2(x_of(xv), y_of(v)));
                            }
                        }
                        j += stride;
                    }
                    if pts.len() - 1 > 0 && (pts.len() - 1) % stride != 0 {
                        let (t, v) = pts[pts.len() - 1];
                        if v.is_finite() {
                            if let Some(xv) = nearest_value(xs, t) {
                                line.push(egui::pos2(x_of(xv), y_of(v)));
                            }
                        }
                    }
                } else {
                    // 多取视窗左右各一个相邻采样点，否则视窗落在采样间隔内或边缘时曲线无点可连而消失
                    let vis_start = pts.partition_point(|(t, _)| *t < vx0);
                    let vis_end = pts
                        .partition_point(|(t, _)| *t <= vx1)
                        .min(pts.len());
                    let start = vis_start.saturating_sub(1);
                    let end = (vis_end + 1).min(pts.len());
                    if end > start {
                        let n = end - start;
                        let stride = (n / max_pts).max(1);
                        let mut j = start;
                        while j < end {
                            let (t, v) = pts[j];
                            if v.is_finite() {
                                line.push(egui::pos2(x_of(t), y_of(v)));
                            }
                            j += stride;
                        }
                        if end - 1 > start && (end - 1 - start) % stride != 0 {
                            let (t, v) = pts[end - 1];
                            if v.is_finite() {
                                line.push(egui::pos2(x_of(t), y_of(v)));
                            }
                        }
                    }
                }
                let lw = self
                    .graph_line_widths
                    .get(key)
                    .copied()
                    .unwrap_or(self.graph_line_width)
                    .clamp(0.5, 6.0);
                if line.len() >= 2 {
                    clipped.add(egui::Shape::line(line.clone(), Stroke::new(lw, color)));
                } else if line.len() == 1 {
                    clipped.circle_filled(line[0], (lw * 1.5).max(2.4), color);
                }
                let style = self
                    .graph_samples
                    .get(key)
                    .copied()
                    .unwrap_or_default();
                if style != SampleStyle::None && !line.is_empty() {
                    let mstride = (line.len() / 400).max(1);
                    let half = (lw * 1.9).max(3.0);
                    let mut mi = 0;
                    while mi < line.len() {
                        let p = line[mi];
                        if p.x < plot_rect.left() || p.x > plot_rect.right() {
                            mi += mstride;
                            continue;
                        }
                        match style {
                            SampleStyle::Square => {
                                clipped.rect_filled(
                                    egui::Rect::from_center_size(
                                        p,
                                        egui::vec2(half * 2.0, half * 2.0),
                                    ),
                                    CornerRadius::same(0),
                                    color,
                                );
                            }
                            SampleStyle::Circle => {
                                clipped.circle_filled(p, half, color);
                            }
                            SampleStyle::None => {}
                        }
                        mi += mstride;
                    }
                }
            }

            // cursors + readout
            let suf = if xy { "" } else { "s" };
            let xdec = self.graph_axis_x.decimals;
            let ydec = self.graph_axis_y.decimals;
            let x_txt = |v: f64| -> String {
                if xy {
                    format!("X = {}", fmt_axis_num(v, xdec, 4))
                } else if let Some(origin) = abs_origin {
                    format!("t = {}", format_unix_abs(origin + v))
                } else if let Some(d) = xdec {
                    format!("t = {:.*} s", d as usize, v)
                } else {
                    format!("t = {v:.4} s")
                }
            };
            let draw_cursor = |xv: f64, label: &str, color: Color32, yoff: f32| {
                let cx = x_of(xv);
                if cx >= plot_rect.left() - 1.0 && cx <= plot_rect.right() + 1.0 {
                    painter.line_segment(
                        [
                            egui::pos2(cx, plot_rect.top()),
                            egui::pos2(cx, plot_rect.bottom()),
                        ],
                        Stroke::new(1.2, color),
                    );
                    painter.text(
                        egui::pos2(cx + 3.0, plot_rect.top() + yoff),
                        egui::Align2::LEFT_TOP,
                        label,
                        FontId::monospace(axis_fs),
                        color,
                    );
                }
            };

            let mut read_lines: Vec<(Option<Color32>, String)> = Vec::new();
            let hover_x = pointer.map(|p| {
                let raw = vx0 + ((p.x - plot_rect.left()) / plot_w) as f64 * view_span;
                snap_nearest(&self.graph_snap.vals, raw)
            });
            if self.graph_diff {
                let a = self.graph_cursor_a;
                let b = self.graph_cursor_b;
                if let Some(ca) = a {
                    draw_cursor(ca, "A", warn(), 2.0);
                }
                if let Some(cb) = b {
                    draw_cursor(cb, "B", pal().cursor_b, (axis_fs * 1.6).max(14.0));
                }
                match (a, b) {
                    (Some(ca), Some(cb)) => {
                        let dt = cb - ca;
                        let fmt_xval = |v: f64| -> String {
                            match xdec {
                                Some(d) => format!("{:.*}", d as usize, v),
                                None => format!("{v:.4}"),
                            }
                        };
                        if let Some(origin) = abs_origin {
                            read_lines.push((
                                Some(warn()),
                                format!("A {}", format_unix_abs(origin + ca)),
                            ));
                            read_lines.push((
                                Some(warn()),
                                format!(
                                    "B {}   Δ {}{suf}",
                                    format_unix_abs(origin + cb),
                                    fmt_xval(dt)
                                ),
                            ));
                        } else {
                            read_lines.push((
                                Some(warn()),
                                format!(
                                    "A {}{suf}   B {}{suf}   Δ {}{suf}",
                                    fmt_xval(ca),
                                    fmt_xval(cb),
                                    fmt_xval(dt)
                                ),
                            ));
                        }
                        for k in &visible {
                            let color = self.graph_color(k);
                            let va = graph_value_at(
                                &self.series,
                                x_series,
                                k,
                                ca,
                            );
                            let vb = graph_value_at(
                                &self.series,
                                x_series,
                                k,
                                cb,
                            );
                            let u = self
                                .graph_units
                                .get(k)
                                .map(|s| s.as_str())
                                .unwrap_or("");
                            if let (Some(va), Some(vb)) = (va, vb) {
                                let dv = vb - va;
                                let dv_txt = if dv >= 0.0 {
                                    format!("+{}", fmt_axis_num(dv, ydec, 3))
                                } else {
                                    fmt_axis_num(dv, ydec, 3)
                                };
                                read_lines.push((
                                    Some(color),
                                    format!(
                                        "{}  {} → {}  Δ {} {u}",
                                        truncate(&k.sig_name, 18),
                                        fmt_axis_num(va, ydec, 3),
                                        fmt_axis_num(vb, ydec, 3),
                                        dv_txt
                                    ),
                                ));
                            } else {
                                read_lines.push((
                                    Some(color),
                                    format!("{}  —", truncate(&k.sig_name, 18)),
                                ));
                            }
                        }
                    }
                    _ => {
                        read_lines.push((
                            Some(dim()),
                            "单击图面放置 A / B 光标，或拖拽竖线移动".to_string(),
                        ));
                    }
                }
            } else {
                let pinned = self.graph_cursor_a;
                let read_x = pinned.or(hover_x);
                if let Some(ca) = pinned {
                    draw_cursor(ca, "A", warn(), 2.0);
                } else if let Some(hx) = hover_x {
                    let cx = x_of(hx).clamp(plot_rect.left(), plot_rect.right());
                    painter.line_segment(
                        [
                            egui::pos2(cx, plot_rect.top()),
                            egui::pos2(cx, plot_rect.bottom()),
                        ],
                        Stroke::new(1.0, pal().hover_cursor),
                    );
                }
                if let Some(rx) = read_x {
                    let head = if pinned.is_some() {
                        format!("光标 A  {}", x_txt(rx))
                    } else {
                        x_txt(rx)
                    };
                    read_lines.push((
                        Some(if pinned.is_some() { warn() } else { dim() }),
                        head,
                    ));
                    if self.graph_show_values || pinned.is_some() {
                        for k in &visible {
                            let color = self.graph_color(k);
                            let u = self
                                .graph_units
                                .get(k)
                                .map(|s| s.as_str())
                                .unwrap_or("");
                            let val = graph_value_at(&self.series, x_series, k, rx);
                            let text = match val {
                                Some(v) => format!(
                                    "{}  {} {u}",
                                    truncate(&k.sig_name, 18),
                                    fmt_axis_num(v, ydec, 3)
                                ),
                                None => format!(
                                    "{}  —",
                                    truncate(&k.sig_name, 18)
                                ),
                            };
                            read_lines.push((Some(color), text));
                        }
                    }
                }
            }

            self.graph_readout_visible = !read_lines.is_empty();
            if !read_lines.is_empty() {
                let char_w = axis_fs * 0.6286;
                let line_h = axis_fs * 1.43;
                let max_chars = ((plot_w - 44.0) / char_w).max(16.0) as usize;
                let lines: Vec<(Option<Color32>, String)> = read_lines
                    .iter()
                    .map(|(c, s)| (*c, truncate(s, max_chars)))
                    .collect();
                let widest = lines
                    .iter()
                    .map(|(_, s)| s.chars().count())
                    .max()
                    .unwrap_or(0);
                let box_w = (widest as f32 * char_w + 28.0).min(plot_w - 16.0);
                let box_h = lines.len() as f32 * line_h + 8.0;
                let max_x = (plot_w - box_w - 2.0).max(2.0);
                let max_y = (plot_h - box_h - 2.0).max(2.0);
                self.graph_readout_pos.x = self.graph_readout_pos.x.clamp(2.0, max_x);
                self.graph_readout_pos.y = self.graph_readout_pos.y.clamp(2.0, max_y);
                self.graph_readout_size = egui::vec2(box_w, box_h);
                let bx = plot_rect.left() + self.graph_readout_pos.x;
                let by = plot_rect.top() + self.graph_readout_pos.y;
                let brect =
                    egui::Rect::from_min_size(egui::pos2(bx, by), egui::vec2(box_w, box_h));
                painter.rect_filled(
                    brect,
                    CornerRadius::same(3),
                    pal().readout_bg,
                );
                painter.rect_stroke(
                    brect,
                    CornerRadius::same(3),
                    Stroke::new(1.0, border()),
                    egui::StrokeKind::Inside,
                );
                let mut ty = by + 4.0;
                let sw = (axis_fs * 0.67).max(5.0);
                for (ci, (color, text)) in lines.iter().enumerate() {
                    let tx = bx + 8.0;
                    if ci > 0 {
                        if let Some(c) = color {
                            painter.rect_filled(
                                egui::Rect::from_min_size(
                                    egui::pos2(tx, ty + (line_h - sw) * 0.5),
                                    egui::vec2(sw, sw),
                                ),
                                CornerRadius::same(1),
                                *c,
                            );
                        }
                    }
                    painter.text(
                        egui::pos2(tx + sw + 5.0, ty),
                        egui::Align2::LEFT_TOP,
                        text,
                        FontId::monospace(axis_fs),
                        color.unwrap_or(fg()),
                    );
                    ty += line_h;
                }
            }

            // legend (top-right) — click an entry to hide that signal
            let l_char_w = legend_fs * 0.6;
            let row_h = legend_fs * 1.62;
            let l_sw = (legend_fs * 0.86).max(6.0);
            let mut ly = plot_rect.top() + 6.0;
            let mut legend_click: Option<SignalKey> = None;
            for (li, key) in visible.iter().enumerate() {
                let color = self.graph_color(key);
                let label = truncate(
                    &format!("{} :: {}", key.msg_name, key.sig_name),
                    34,
                );
                let w = label.chars().count() as f32 * l_char_w + 34.0;
                let lx = (plot_rect.right() - w - 6.0).max(plot_rect.left() + 6.0);
                let lrect = egui::Rect::from_min_size(
                    egui::pos2(lx - 4.0, ly),
                    egui::vec2(w + 4.0, (row_h - 1.0).max(10.0)),
                );
                let lr = ui
                    .interact(
                        lrect,
                        ui.scope_id().with(("graph_legend", li)),
                        Sense::click(),
                    )
                    .on_hover_text("点击隐藏该信号曲线");
                if lr.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                painter.rect_filled(
                    lrect,
                    CornerRadius::same(2),
                    if lr.hovered() {
                        pal().legend_hover_bg
                    } else {
                        pal().legend_bg
                    },
                );
                painter.rect_filled(
                    egui::Rect::from_min_size(
                        egui::pos2(lx, ly + (row_h - l_sw) * 0.5),
                        egui::vec2(l_sw, l_sw),
                    ),
                    CornerRadius::same(1),
                    color,
                );
                painter.text(
                    egui::pos2(lx + l_sw + 5.0, ly + 1.0),
                    egui::Align2::LEFT_TOP,
                    label,
                    FontId::monospace(legend_fs),
                    pal().legend_text,
                );
                painter.text(
                    egui::pos2(lrect.right() - 6.0, ly + 1.0),
                    egui::Align2::RIGHT_TOP,
                    "×",
                    FontId::proportional(legend_fs * 1.05),
                    if lr.hovered() { err_red() } else { weak() },
                );
                if lr.clicked() {
                    legend_click = Some((*key).clone());
                }
                ly += row_h;
            }
            if let Some(k) = legend_click {
                self.graph_hidden.insert(k);
            }
        }

        self.plot_ui_context_menu(&response, &visible, None);
    }

    fn plot_ui_context_menu(
        &mut self,
        response: &egui::Response,
        visible: &[SignalKey],
        focus_key: Option<SignalKey>,
    ) {
        let mut fit = false;
        let mut clear_cur = false;
        let mut pick_tf: Option<TimeFormat> = None;
        let mut pick_xdec: Option<Option<u8>> = None;
        let mut pick_lw: Option<f32> = None;
        let mut open_display = false;
        let mut open_export = false;
        let mut sample_all_menu: Option<SampleStyle> = None;
        let mut toggle_grid: Option<bool> = None;
        let cur_tf = self.time_format;
        let sep_mode = self.graph_y_separate;
        let cur_xdec = if sep_mode {
            focus_key
                .as_ref()
                .and_then(|k| self.graph_signal_axes.get(k))
                .and_then(|p| p.x.decimals)
                .or_else(|| {
                    if focus_key.is_none() {
                        self.graph_axis_dlg_target_for()
                            .and_then(|k| self.graph_signal_axes.get(&k))
                            .and_then(|p| p.x.decimals)
                    } else {
                        None
                    }
                })
        } else {
            self.graph_axis_x.decimals
        };
        let cur_lw = self.graph_line_width;
        let cur_grid = self.graph_show_grid;
        response.context_menu(|ui| {
            if ui.button("坐标轴与显示设置…").clicked() {
                open_display = true;
                ui.close();
            }
            if ui.button("适应全部（Fit all signals）").clicked() {
                fit = true;
                ui.close();
            }
            if ui.button("清除光标").clicked() {
                clear_cur = true;
                ui.close();
            }
            ui.separator();
            if ui
                .checkbox(&mut { cur_grid }, "显示网格线")
                .clicked()
            {
                toggle_grid = Some(!cur_grid);
                ui.close();
            }
            ui.menu_button("时间格式", |ui| {
                for opt in [TimeFormat::Relative, TimeFormat::Absolute] {
                    if ui.radio(cur_tf == opt, opt.label()).clicked() {
                        pick_tf = Some(opt);
                        ui.close();
                    }
                }
            });
            ui.menu_button(
                if sep_mode {
                    "当前子图 X 轴小数位"
                } else {
                    "X 轴小数位"
                },
                |ui| {
                    if ui.radio(cur_xdec.is_none(), "自动（随缩放区间）").clicked() {
                        pick_xdec = Some(None);
                        ui.close();
                    }
                    ui.separator();
                    for d in 0u8..=6 {
                        if ui.radio(cur_xdec == Some(d), format!("{d} 位小数")).clicked() {
                            pick_xdec = Some(Some(d));
                            ui.close();
                        }
                    }
                },
            );
            ui.menu_button("曲线线宽", |ui| {
                for w in [1.0f32, 1.5, 2.0, 3.0, 4.0, 5.0] {
                    if ui
                        .radio((cur_lw - w).abs() < 0.01, format!("{w:.1} px"))
                        .clicked()
                    {
                        pick_lw = Some(w);
                        ui.close();
                    }
                }
            });
            ui.menu_button("默认采样点样式", |ui| {
                for (st, name) in [
                    (SampleStyle::None, "无 None"),
                    (SampleStyle::Square, "方块 Square"),
                    (SampleStyle::Circle, "圆点 Circle"),
                ] {
                    if ui.button(name).clicked() {
                        sample_all_menu = Some(st);
                        ui.close();
                    }
                }
            });
            if ui.button("导出数据 (CSV)…").clicked() {
                open_export = true;
                ui.close();
            }
            ui.separator();
            ui.label(
                RichText::new(
                    if sep_mode && self.graph_x_per_subplot {
                        "共用模式：滚轮缩放X · Ctrl+滚轮/左侧Y轴滚轮缩放Y · 拖左侧Y轴平移Y · 拖图面平移X · 双击适应\n独立子图（X 轴子图独立）：操作只作用于鼠标所在子图 · 双击该子图恢复默认范围"
                    } else if sep_mode {
                        "共用模式：滚轮缩放X · Ctrl+滚轮/左侧Y轴滚轮缩放Y · 拖左侧Y轴平移Y · 拖图面平移X · 双击适应\n独立子图（X 轴全局缩放）：滚轮/拖动任意子图同步缩放所有子图 X 轴 · 双击恢复全部 X 轴范围与该子图 Y 轴"
                    } else {
                        "共用模式：滚轮缩放X · Ctrl+滚轮/左侧Y轴滚轮缩放Y · 拖左侧Y轴平移Y · 拖图面平移X · 双击适应"
                    },
                )
                .color(weak())
                .size(11.0),
            );
        });
        if fit {
            self.graph_clear_views();
        }
        if clear_cur {
            self.graph_cursor_a = None;
            self.graph_cursor_b = None;
        }
        if let Some(tf) = pick_tf {
            self.time_format = tf;
            self.save_settings();
        }
        if let Some(grid) = toggle_grid {
            self.graph_show_grid = grid;
            self.save_settings();
        }
        if let Some(dec) = pick_xdec {
            if self.graph_y_separate {
                if let Some(key) = focus_key
                    .clone()
                    .or_else(|| self.graph_axis_dlg_target_for())
                {
                    let mut pair = self.graph_axis_pair(&key);
                    pair.x.decimals = dec.map(|d| d.min(6));
                    self.commit_graph_axis_format(Some(&key), Some(pair.x), None);
                }
            } else {
                let mut fmt = self.graph_axis_x;
                fmt.decimals = dec.map(|d| d.min(6));
                self.commit_graph_axis_format(None, Some(fmt), None);
            }
        }
        if let Some(w) = pick_lw {
            self.graph_line_width = w.clamp(0.5, 6.0);
            self.save_settings();
        }
        if open_display {
            if let (Some(k), true) = (focus_key.as_ref(), self.graph_y_separate) {
                self.graph_axis_dlg_target = Some(k.clone());
            }
            self.open_graph_settings_dialog();
        }
        if open_export {
            self.graph_export_dialog = true;
            self.graph_export_sel = visible.iter().cloned().collect();
            self.graph_export_msg.clear();
            let stem = self
                .log
                .as_ref()
                .and_then(|l| l.path.file_stem().map(|s| s.to_string_lossy().to_string()))
                .unwrap_or_else(|| "graph".to_string());
            self.graph_export_path = format!("{stem}_export.csv");
        }
        if let Some(st) = sample_all_menu {
            for k in &self.selected_signals {
                if st == SampleStyle::None {
                    self.graph_samples.remove(k);
                } else {
                    self.graph_samples.insert(k.clone(), st);
                }
            }
            self.save_settings();
        }
    }

    fn plot_ui_independent(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        response: &egui::Response,
        visible: &[SignalKey],
        x_key: Option<SignalKey>,
        xy: bool,
        abs_origin: Option<f64>,
        axis_fs: f32,
        _legend_fs: f32,
    ) {
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, CornerRadius::same(0), graph_bg());
        let n = visible.len();
        if n == 0 {
            return;
        }
        ensure_graph_snap(
            &mut self.graph_snap,
            self.series_ver,
            &self.series,
            visible,
            xy,
            x_key.as_ref(),
        );
        self.snap_existing_cursors();
        let axis_scale = axis_fs / 10.5;
        let show_grid = self.graph_show_grid;
        let left_gutter = (18.0 + 86.0 * axis_scale).min(rect.width() * 0.45);
        let plot_x0 = rect.left() + left_gutter;
        let plot_x1 = (rect.right() - 14.0).max(plot_x0 + 40.0);
        let title_h = (axis_fs * 1.45).max(15.0);
        let x_label_h = if abs_origin.is_some() {
            axis_fs * 1.9 + 12.0
        } else {
            axis_fs * 1.5 + 10.0
        };
        let gap = (8.0 * axis_scale).max(6.0);
        let top_pad = (4.0 * axis_scale).max(2.0);
        let bottom_pad = 2.0;
        let reserved = top_pad
            + bottom_pad
            + n as f32 * (title_h + x_label_h)
            + n.saturating_sub(1) as f32 * gap;
        let plot_h = ((rect.height() - reserved) / n as f32).max(24.0);
        let mut plot_rects: Vec<egui::Rect> = Vec::with_capacity(n);
        let mut row_y = rect.top() + top_pad;
        for _ in 0..n {
            let ptop = row_y + title_h;
            plot_rects.push(egui::Rect::from_min_max(
                egui::pos2(plot_x0, ptop),
                egui::pos2(plot_x1, ptop + plot_h),
            ));
            row_y = ptop + plot_h + x_label_h + gap;
        }

        struct SubView {
            key: SignalKey,
            x_base: (f64, f64),
            x_view: (f64, f64),
            y_base: (f64, f64),
            ys: f64,
            yc: f64,
            pair: AxisPair,
        }
        let mk_view = |app: &Self, key: &SignalKey| -> SubView {
            let pair = app.graph_axis_pair(key);
            let x_base = app.graph_sig_x_base(key);
            let x_view = if app.graph_x_per_subplot {
                clamp_x_view(x_base, app.graph_sig_zoom.get(key).copied())
            } else {
                app.graph_sig_x_view_global(x_base)
            };
            let y_base = app.graph_sig_y_base(key);
            let ys = app
                .graph_sig_y_scale
                .get(key)
                .copied()
                .unwrap_or(1.0)
                .clamp(0.25, 200.0);
            let yc = clamp_y_pan(
                app.graph_sig_y_pan.get(key).copied().unwrap_or(0.5),
                ys,
            );
            SubView {
                key: key.clone(),
                x_base,
                x_view,
                y_base,
                ys,
                yc,
                pair,
            }
        };
        let mut views: Vec<SubView> = visible.iter().map(|k| mk_view(self, k)).collect();

        let hover_pos = response.hover_pos();
        let pointer = hover_pos;
        let readout_area_min = egui::pos2(plot_x0, rect.top() + 2.0);
        let readout_area_w = (plot_x1 - plot_x0).max(1.0);
        let readout_area_h = (rect.height() - 4.0).max(1.0);
        let readout_rect = egui::Rect::from_min_size(
            readout_area_min + self.graph_readout_pos,
            self.graph_readout_size,
        );
        let hover_readout = self.graph_readout_visible
            && self.graph_readout_size.x > 1.0
            && hover_pos
                .map(|p| readout_rect.contains(p))
                .unwrap_or(false);
        if self.graph_drag_readout {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if hover_readout {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        let hovered_plot = hover_pos.and_then(|p| plot_rects.iter().position(|r| r.contains(p)));
        let hovered_gutter = hover_pos.and_then(|p| {
            plot_rects.iter().position(|r| {
                p.x >= rect.left() && p.x < r.left() && p.y >= r.top() && p.y <= r.bottom()
            })
        });
        let ctrl_down = ui.input(|i| i.modifiers.ctrl);

        if response.double_clicked() && !hover_readout {
            if let Some(i) = hovered_plot {
                let key = visible[i].clone();
                if self.graph_x_per_subplot {
                    self.graph_sig_zoom.remove(&key);
                } else {
                    self.graph_zoom = None;
                }
                self.graph_sig_y_scale.remove(&key);
                self.graph_sig_y_pan.remove(&key);
            }
        }
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.5 {
            if let Some(p) = hover_pos {
                let y_idx = hovered_gutter
                    .or_else(|| if ctrl_down { hovered_plot } else { None });
                if let Some(i) = y_idx {
                    let r = plot_rects[i];
                    let key = views[i].key.clone();
                    let ys = views[i].ys;
                    let ys = if scroll > 0.0 {
                        (ys * 1.15).min(200.0)
                    } else {
                        ys / 1.15
                    }
                    .clamp(0.25, 200.0);
                    let pfrac = (1.0 - (p.y - r.top()) / r.height().max(1.0))
                        .clamp(0.0, 1.0) as f64;
                    let pan = self.graph_sig_y_pan.get(&key).copied().unwrap_or(0.5);
                    let f_at = pan + (pfrac - 0.5) / views[i].ys;
                    let npan = clamp_y_pan(f_at - (pfrac - 0.5) / ys, ys);
                    self.graph_sig_y_scale.insert(key.clone(), ys);
                    self.graph_sig_y_pan.insert(key, npan);
                } else if let Some(i) = hovered_plot {
                    let r = plot_rects[i];
                    let frac = ((p.x - r.left()) / r.width().max(1.0)) as f64;
                    let factor = if scroll > 0.0 { 0.85 } else { 1.0 / 0.85 };
                    if self.graph_x_per_subplot {
                        let key = views[i].key.clone();
                        match zoom_x_view_at(views[i].x_base, views[i].x_view, frac, factor)
                        {
                            Some(z) => {
                                self.graph_sig_zoom.insert(key, z);
                            }
                            None => {
                                self.graph_sig_zoom.remove(&key);
                            }
                        }
                    } else {
                        let ref_base = self.graph_shared_sig_x_base();
                        let ref_view = clamp_x_view(ref_base, self.graph_zoom);
                        self.graph_zoom =
                            zoom_x_view_at(ref_base, ref_view, frac, factor);
                    }
                }
            }
        }
        if response.drag_started() {
            ui.memory_mut(|m| m.request_focus(response.id));
            self.graph_drag_cursor = 0;
            self.graph_drag_readout = false;
            self.graph_drag_signal = None;
            let origin = ui
                .input(|i| i.pointer.press_origin())
                .or(pointer);
            if let Some(p) = origin {
                if readout_rect.contains(p) {
                    self.graph_drag_readout = true;
                } else {
                    let in_gutter = plot_rects.iter().position(|r| {
                        p.x >= rect.left()
                            && p.x < r.left()
                            && p.y >= r.top()
                            && p.y <= r.bottom()
                    });
                    let in_plot = plot_rects.iter().position(|r| r.contains(p));
                    if let Some(i) = in_gutter {
                        self.graph_drag_cursor = 3;
                        self.graph_drag_signal = Some(visible[i].clone());
                    } else if let Some(i) = in_plot {
                        self.graph_drag_signal = Some(visible[i].clone());
                        let r = plot_rects[i];
                        let v = &views[i];
                        let span = (v.x_view.1 - v.x_view.0).max(1e-12);
                        let dist = |c: Option<f64>| -> f32 {
                            c.map(|val| {
                                let cx = r.left()
                                    + ((val - v.x_view.0) / span) as f32 * r.width();
                                (cx - p.x).abs()
                            })
                            .unwrap_or(f32::INFINITY)
                        };
                        let da = dist(self.graph_cursor_a);
                        let db = if self.graph_diff {
                            dist(self.graph_cursor_b)
                        } else {
                            f32::INFINITY
                        };
                        if da.min(db) < 7.0 {
                            self.graph_drag_cursor = if da <= db { 1 } else { 2 };
                            self.graph_active_cursor = self.graph_drag_cursor;
                        }
                    }
                }
            }
        }
        if response.dragged() {
            let delta = response.drag_delta();
            if self.graph_drag_readout {
                let max_x = (readout_area_w - self.graph_readout_size.x - 2.0).max(2.0);
                let max_y = (readout_area_h - self.graph_readout_size.y - 2.0).max(2.0);
                self.graph_readout_pos.x =
                    (self.graph_readout_pos.x + delta.x).clamp(2.0, max_x);
                self.graph_readout_pos.y =
                    (self.graph_readout_pos.y + delta.y).clamp(2.0, max_y);
            } else if let Some(active_key) = self.graph_drag_signal.clone() {
                if let Some(i) = visible.iter().position(|k| k == &active_key) {
                    let r = plot_rects[i];
                    if self.graph_drag_cursor == 3 {
                        let ys = self
                            .graph_sig_y_scale
                            .get(&active_key)
                            .copied()
                            .unwrap_or(1.0)
                            .clamp(0.25, 200.0);
                        let pan = self
                            .graph_sig_y_pan
                            .get(&active_key)
                            .copied()
                            .unwrap_or(0.5);
                        let npan = clamp_y_pan(
                            pan + delta.y as f64 / r.height().max(1.0) as f64 / ys,
                            ys,
                        );
                        self.graph_sig_y_pan.insert(active_key.clone(), npan);
                    } else if self.graph_drag_cursor != 0 {
                        if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                            let v = &views[i];
                            let raw = (v.x_view.0
                                + ((p.x - r.left()) / r.width().max(1.0)) as f64
                                    * (v.x_view.1 - v.x_view.0))
                                .clamp(v.x_base.0, v.x_base.1);
                            let xv = snap_nearest(&self.graph_snap.vals, raw);
                            if self.graph_drag_cursor == 1 {
                                self.graph_cursor_a = Some(xv);
                                self.graph_active_cursor = 1;
                            } else {
                                self.graph_cursor_b = Some(xv);
                                self.graph_active_cursor = 2;
                            }
                        }
                    } else if delta.x != 0.0 {
                        let frac = delta.x as f64 / r.width().max(1.0) as f64;
                        if self.graph_x_per_subplot {
                            let v = &views[i];
                            let next = pan_x_view_by(v.x_base, v.x_view, frac);
                            match next {
                                Some(z) => {
                                    self.graph_sig_zoom.insert(active_key.clone(), z);
                                }
                                None => {
                                    self.graph_sig_zoom.remove(&active_key);
                                }
                            }
                        } else {
                            let ref_base = self.graph_shared_sig_x_base();
                            let ref_view = clamp_x_view(ref_base, self.graph_zoom);
                            self.graph_zoom =
                                pan_x_view_by(ref_base, ref_view, frac);
                        }
                    }
                }
            }
        }
        if response.drag_stopped() {
            self.graph_drag_cursor = 0;
            self.graph_drag_readout = false;
            self.graph_drag_signal = None;
        }
        if response.clicked() {
            ui.memory_mut(|m| m.request_focus(response.id));
            if let Some(p) = response.interact_pointer_pos() {
                if !readout_rect.contains(p) {
                    if let Some(i) =
                        plot_rects.iter().position(|r| r.contains(p))
                    {
                        let r = plot_rects[i];
                        let v = &views[i];
                        let raw = (v.x_view.0
                            + ((p.x - r.left()) / r.width().max(1.0)) as f64
                                * (v.x_view.1 - v.x_view.0))
                            .clamp(v.x_base.0, v.x_base.1);
                        let xv = snap_nearest(&self.graph_snap.vals, raw);
                        if self.graph_diff {
                            let da = self
                                .graph_cursor_a
                                .map(|val| (val - xv).abs())
                                .unwrap_or(f64::INFINITY);
                            let db = self
                                .graph_cursor_b
                                .map(|val| (val - xv).abs())
                                .unwrap_or(f64::INFINITY);
                            if da <= db {
                                self.graph_cursor_a = Some(xv);
                                self.graph_active_cursor = 1;
                            } else {
                                self.graph_cursor_b = Some(xv);
                                self.graph_active_cursor = 2;
                            }
                        } else {
                            self.graph_cursor_a = Some(xv);
                            self.graph_active_cursor = 1;
                        }
                    }
                }
            }
        }
        views = visible.iter().map(|k| mk_view(self, k)).collect();
        let hover_now = hover_pos.and_then(|p| {
            hovered_plot.map(|i| {
                let r = plot_rects[i];
                let v = &views[i];
                let raw = (v.x_view.0
                    + ((p.x - r.left()) / r.width().max(1.0)) as f64
                        * (v.x_view.1 - v.x_view.0))
                    .clamp(v.x_base.0, v.x_base.1);
                snap_nearest(&self.graph_snap.vals, raw)
            })
        });
        self.graph_hover_x = hover_now;
        let kb_ok = !ui.ctx().text_edit_focused()
            && (response.has_focus() || response.hovered());
        let mut arrow_dir = 0i32;
        if kb_ok {
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft)) {
                arrow_dir = -1;
            } else if ui
                .input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight))
            {
                arrow_dir = 1;
            }
        }
        if arrow_dir != 0 {
            if let Some(nv) = self.step_active_cursor(arrow_dir) {
                let mut panned = false;
                if self.graph_x_per_subplot {
                    for k in visible {
                        let base = self.graph_sig_x_base(k);
                        let view = clamp_x_view(base, self.graph_sig_zoom.get(k).copied());
                        if nv < view.0 || nv > view.1 {
                            let span = (view.1 - view.0).max(1e-12);
                            let margin = span * 0.05;
                            let a = if nv < view.0 {
                                nv - margin
                            } else {
                                nv - span + margin
                            };
                            match set_x_zoom_result(base, a, a + span) {
                                Some(z) => {
                                    self.graph_sig_zoom.insert(k.clone(), z);
                                }
                                None => {
                                    self.graph_sig_zoom.remove(k);
                                }
                            }
                            panned = true;
                        }
                    }
                } else {
                    let ref_base = self.graph_shared_sig_x_base();
                    let ref_view = clamp_x_view(ref_base, self.graph_zoom);
                    if nv < ref_view.0 || nv > ref_view.1 {
                        let span = (ref_view.1 - ref_view.0).max(1e-12);
                        let margin = span * 0.05;
                        let a = if nv < ref_view.0 {
                            nv - margin
                        } else {
                            nv - span + margin
                        };
                        self.graph_zoom = set_x_zoom_result(ref_base, a, a + span);
                        panned = true;
                    }
                }
                if panned {
                    views = visible.iter().map(|k| mk_view(self, k)).collect();
                }
            }
        }
        let hover_x_val = self.graph_hover_x;

        let axis_txt = pal().graph_axis_text;
        let grid = pal().graph_grid;
        let minor_grid = with_alpha(grid, ((grid.a() as f32) * 0.45) as u8);
        let border_col = border();
        let x_series: Option<&Vec<(f64, f64)>> = if xy {
            x_key.as_ref().and_then(|k| self.series.get(k))
        } else {
            None
        };
        let mut hide_key: Option<SignalKey> = None;
        let mut label_a_done = false;
        let mut label_b_done = false;

        for (i, v) in views.iter().enumerate() {
            let key = &v.key;
            let color = self.graph_color(key);
            let r = plot_rects[i];
            let pw = r.width().max(1.0);
            let ph = r.height().max(1.0);
            let (vx0, vx1) = v.x_view;
            let xspan = (vx1 - vx0).max(1e-12);
            let x_of = |x: f64| -> f32 {
                r.left() + ((x - vx0) / xspan) as f32 * pw
            };
            let (ylo, yhi) = v.y_base;
            let ys = v.ys;
            let yc = v.yc;
            let y_of = |val: f64| -> f32 {
                let f = (val - ylo) / (yhi - ylo).max(1e-12);
                let sf = (f - yc) * ys + 0.5;
                r.bottom() - sf as f32 * ph
            };

            // subplot title (click to hide)
            let unit = self
                .graph_units
                .get(key)
                .map(|s| s.as_str())
                .unwrap_or("");
            let unit_txt = if unit.is_empty() {
                String::new()
            } else {
                format!(" ({unit})")
            };
            let title = truncate(
                &format!("{} :: {}{}", key.msg_name, key.sig_name, unit_txt),
                46,
            );
            let title_w = (title.chars().count() as f32 * axis_fs * 0.66 + 22.0)
                .min(pw)
                .max(14.0);
            let trect = egui::Rect::from_min_size(
                egui::pos2(r.left(), r.top() - title_h),
                egui::vec2(title_w, title_h),
            );
            let tr = ui
                .interact(
                    trect,
                    ui.scope_id().with(("graph_sub_title", i)),
                    Sense::click(),
                )
                .on_hover_text("点击隐藏该信号子图（可在左侧信号栏重新显示）");
            if tr.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            painter.rect_filled(
                trect,
                CornerRadius::same(2),
                if tr.hovered() {
                    pal().legend_hover_bg
                } else {
                    Color32::TRANSPARENT
                },
            );
            let sw = (axis_fs * 0.62).max(5.0);
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(r.left() + 3.0, r.top() - title_h + (title_h - sw) * 0.5),
                    egui::vec2(sw, sw),
                ),
                CornerRadius::same(1),
                color,
            );
            painter.text(
                egui::pos2(r.left() + sw + 7.0, r.top() - title_h + 1.0),
                egui::Align2::LEFT_TOP,
                title,
                FontId::monospace(axis_fs),
                color,
            );
            if tr.clicked() {
                hide_key = Some(key.clone());
            }

            let x_target = (pw
                / (if abs_origin.is_some() { 118.0 } else { 105.0 } * axis_scale))
                .floor()
                .clamp(2.0, 8.0) as f64;
            let (x_major, x_minor, _) = compute_axis_ticks(
                vx0,
                vx1,
                v.pair.x.major,
                v.pair.x.minor,
                x_target,
            );
            if show_grid {
                for xv in &x_minor {
                    let x = x_of(*xv);
                    if x > r.left() + 0.5 && x < r.right() - 0.5 {
                        painter.line_segment(
                            [egui::pos2(x, r.top()), egui::pos2(x, r.bottom())],
                            Stroke::new(1.0, minor_grid),
                        );
                    }
                }
                for xv in &x_major {
                    let x = x_of(*xv);
                    if x > r.left() + 0.5 && x < r.right() - 0.5 {
                        painter.line_segment(
                            [egui::pos2(x, r.top()), egui::pos2(x, r.bottom())],
                            Stroke::new(1.0, grid),
                        );
                    }
                }
            }
            for xv in &x_minor {
                let x = x_of(*xv);
                if x >= r.left() && x <= r.right() {
                    painter.line_segment(
                        [egui::pos2(x, r.bottom()), egui::pos2(x, r.bottom() + 3.0)],
                        Stroke::new(1.0, border_col),
                    );
                }
            }
            let auto_x_dec = if xspan < 0.01 {
                5
            } else if xspan < 1.0 {
                4
            } else {
                2
            };
            for xv in &x_major {
                let x = x_of(*xv);
                if x < r.left() - 0.5 || x > r.right() + 0.5 {
                    continue;
                }
                painter.line_segment(
                    [egui::pos2(x, r.bottom()), egui::pos2(x, r.bottom() + 5.0)],
                    Stroke::new(1.0, border_col),
                );
                let x_align = if (x - r.left()).abs() < 18.0 {
                    egui::Align2::LEFT_TOP
                } else if (r.right() - x).abs() < 18.0 {
                    egui::Align2::RIGHT_TOP
                } else {
                    egui::Align2::CENTER_TOP
                };
                if let Some(origin) = abs_origin {
                    let full = format_unix_abs(origin + *xv);
                    let (date, time) = full.split_once(' ').unwrap_or((full.as_str(), ""));
                    painter.text(
                        egui::pos2(x, r.bottom() + 6.0),
                        x_align,
                        date,
                        FontId::monospace((axis_fs * 0.9).max(8.0)),
                        axis_txt,
                    );
                    painter.text(
                        egui::pos2(x, r.bottom() + 6.0 + axis_fs * 1.08),
                        x_align,
                        time,
                        FontId::monospace(axis_fs),
                        axis_txt,
                    );
                } else {
                    let txt = if xy {
                        fmt_axis_num(*xv, v.pair.x.decimals, 3)
                    } else {
                        format!("{}s", fmt_axis_num(*xv, v.pair.x.decimals, auto_x_dec))
                    };
                    painter.text(
                        egui::pos2(x, r.bottom() + 6.0),
                        x_align,
                        txt,
                        FontId::monospace(axis_fs),
                        axis_txt,
                    );
                }
            }

            let vy_a = ylo + (yc - 0.5 / ys) * (yhi - ylo);
            let vy_b = ylo + (yc + 0.5 / ys) * (yhi - ylo);
            let (yl_tick, yh_tick) = if vy_a <= vy_b {
                (vy_a, vy_b)
            } else {
                (vy_b, vy_a)
            };
            let y_target = (ph / (axis_fs * 2.7).max(18.0))
                .floor()
                .clamp(2.0, 7.0) as f64;
            let (y_major, y_minor, _) = compute_axis_ticks(
                yl_tick,
                yh_tick,
                v.pair.y.major,
                v.pair.y.minor,
                y_target,
            );
            if show_grid {
                for val in &y_minor {
                    let y = y_of(*val);
                    if y > r.top() + 0.5 && y < r.bottom() - 0.5 {
                        painter.line_segment(
                            [egui::pos2(r.left(), y), egui::pos2(r.right(), y)],
                            Stroke::new(1.0, minor_grid),
                        );
                    }
                }
                for val in &y_major {
                    let y = y_of(*val);
                    if y > r.top() + 0.5 && y < r.bottom() - 0.5 {
                        painter.line_segment(
                            [egui::pos2(r.left(), y), egui::pos2(r.right(), y)],
                            Stroke::new(1.0, grid),
                        );
                    }
                }
            }
            for val in &y_minor {
                let y = y_of(*val);
                if y >= r.top() && y <= r.bottom() {
                    painter.line_segment(
                        [egui::pos2(r.left() - 3.0, y), egui::pos2(r.left(), y)],
                        Stroke::new(1.0, border_col),
                    );
                }
            }
            let ax = r.left() - 6.0;
            for val in &y_major {
                let y = y_of(*val);
                if y < r.top() - 1.0 || y > r.bottom() + 1.0 {
                    continue;
                }
                painter.line_segment(
                    [egui::pos2(r.left() - 6.0, y), egui::pos2(r.left(), y)],
                    Stroke::new(1.0, border_col),
                );
                painter.text(
                    egui::pos2(ax, y),
                    egui::Align2::RIGHT_CENTER,
                    fmt_axis_num(*val, v.pair.y.decimals, 3),
                    FontId::monospace(axis_fs),
                    axis_txt,
                );
            }
            painter.line_segment(
                [egui::pos2(r.left(), r.top()), egui::pos2(r.left(), r.bottom())],
                Stroke::new(1.0, border_col),
            );
            painter.line_segment(
                [egui::pos2(r.left(), r.bottom()), egui::pos2(r.right(), r.bottom())],
                Stroke::new(1.0, border_col),
            );

            // curve
            let clipped = painter.with_clip_rect(r);
            if let Some(pts) = self.series.get(key) {
                if !pts.is_empty() {
                    let max_pts = (pw as usize * 2).max(200);
                    let mut line: Vec<egui::Pos2> = Vec::new();
                    if let Some(xs) = x_series {
                        let stride = (pts.len() / max_pts).max(1);
                        let mut j = 0;
                        while j < pts.len() {
                            let (t, val) = pts[j];
                            if val.is_finite() {
                                if let Some(xv) = nearest_value(xs, t) {
                                    line.push(egui::pos2(x_of(xv), y_of(val)));
                                }
                            }
                            j += stride;
                        }
                        if pts.len() - 1 > 0 && (pts.len() - 1) % stride != 0 {
                            let (t, val) = pts[pts.len() - 1];
                            if val.is_finite() {
                                if let Some(xv) = nearest_value(xs, t) {
                                    line.push(egui::pos2(x_of(xv), y_of(val)));
                                }
                            }
                        }
                    } else {
                        let vis_start = pts.partition_point(|(t, _)| *t < vx0);
                        let vis_end = pts.partition_point(|(t, _)| *t <= vx1).min(pts.len());
                        let start = vis_start.saturating_sub(1);
                        let end = (vis_end + 1).min(pts.len());
                        if end > start {
                            let npts = end - start;
                            let stride = (npts / max_pts).max(1);
                            let mut j = start;
                            while j < end {
                                let (t, val) = pts[j];
                                if val.is_finite() {
                                    line.push(egui::pos2(x_of(t), y_of(val)));
                                }
                                j += stride;
                            }
                            if end - 1 > start && (end - 1 - start) % stride != 0 {
                                let (t, val) = pts[end - 1];
                                if val.is_finite() {
                                    line.push(egui::pos2(x_of(t), y_of(val)));
                                }
                            }
                        }
                    }
                    let lw = self
                        .graph_line_widths
                        .get(key)
                        .copied()
                        .unwrap_or(self.graph_line_width)
                        .clamp(0.5, 6.0);
                    if line.len() >= 2 {
                        clipped.add(egui::Shape::line(line.clone(), Stroke::new(lw, color)));
                    } else if line.len() == 1 {
                        clipped.circle_filled(line[0], (lw * 1.5).max(2.4), color);
                    }
                    let style = self
                        .graph_samples
                        .get(key)
                        .copied()
                        .unwrap_or_default();
                    if style != SampleStyle::None && !line.is_empty() {
                        let mstride = (line.len() / 400).max(1);
                        let half = (lw * 1.9).max(3.0);
                        let mut mi = 0;
                        while mi < line.len() {
                            let p = line[mi];
                            if p.x < r.left() || p.x > r.right() {
                                mi += mstride;
                                continue;
                            }
                            match style {
                                SampleStyle::Square => {
                                    clipped.rect_filled(
                                        egui::Rect::from_center_size(
                                            p,
                                            egui::vec2(half * 2.0, half * 2.0),
                                        ),
                                        CornerRadius::same(0),
                                        color,
                                    );
                                }
                                SampleStyle::Circle => {
                                    clipped.circle_filled(p, half, color);
                                }
                                SampleStyle::None => {}
                            }
                            mi += mstride;
                        }
                    }
                }
            }

            // cursors inside this subplot
            let draw_vline = |xv: f64,
                              label: &str,
                              col: Color32,
                              done: &mut bool| {
                let cx = x_of(xv);
                if cx >= r.left() - 1.0 && cx <= r.right() + 1.0 {
                    painter.line_segment(
                        [egui::pos2(cx, r.top()), egui::pos2(cx, r.bottom())],
                        Stroke::new(1.2, col),
                    );
                    if !*done {
                        painter.text(
                            egui::pos2(cx + 3.0, r.top() + 2.0),
                            egui::Align2::LEFT_TOP,
                            label,
                            FontId::monospace(axis_fs),
                            col,
                        );
                        *done = true;
                    }
                }
            };
            if let Some(ca) = self.graph_cursor_a {
                draw_vline(ca, "A", warn(), &mut label_a_done);
            }
            if self.graph_diff {
                if let Some(cb) = self.graph_cursor_b {
                    draw_vline(cb, "B", pal().cursor_b, &mut label_b_done);
                }
            }
            if !self.graph_diff
                && self.graph_cursor_a.is_none()
                && hovered_plot == Some(i)
            {
                if let Some(hx) = hover_x_val {
                    let cx = x_of(hx);
                    if cx >= r.left() && cx <= r.right() {
                        painter.line_segment(
                            [egui::pos2(cx, r.top()), egui::pos2(cx, r.bottom())],
                            Stroke::new(1.0, pal().hover_cursor),
                        );
                    }
                }
            }
        }
        if let Some(k) = hide_key {
            self.graph_hidden.insert(k);
        }

        // global readout
        let active_i = hovered_plot.unwrap_or(0).min(views.len() - 1);
        let xdec = views[active_i].pair.x.decimals;
        let suffix = if xy { "" } else { "s" };
        let x_txt = |v: f64| -> String {
            if xy {
                format!("X = {}", fmt_axis_num(v, xdec, 4))
            } else if let Some(origin) = abs_origin {
                format!("t = {}", format_unix_abs(origin + v))
            } else {
                format!("t = {} s", fmt_axis_num(v, xdec, 4))
            }
        };
        let fmt_xval = |v: f64| -> String { fmt_axis_num(v, xdec, 4) };
        let pair_dec = |k: &SignalKey| -> Option<u8> {
            self.graph_signal_axes.get(k).map(|p| p.y).and_then(|y| y.decimals)
        };
        let mut read_lines: Vec<(Option<Color32>, String)> = Vec::new();
        if self.graph_diff {
            let a = self.graph_cursor_a;
            let b = self.graph_cursor_b;
            match (a, b) {
                (Some(ca), Some(cb)) => {
                    let dt = cb - ca;
                    if let Some(origin) = abs_origin {
                        read_lines.push((
                            Some(warn()),
                            format!("A {}", format_unix_abs(origin + ca)),
                        ));
                        read_lines.push((
                            Some(warn()),
                            format!(
                                "B {}   Δ {}{suffix}",
                                format_unix_abs(origin + cb),
                                fmt_xval(dt)
                            ),
                        ));
                    } else {
                        read_lines.push((
                            Some(warn()),
                            format!(
                                "A {}{suffix}   B {}{suffix}   Δ {}{suffix}",
                                fmt_xval(ca),
                                fmt_xval(cb),
                                fmt_xval(dt)
                            ),
                        ));
                    }
                    for k in visible {
                        let color = self.graph_color(k);
                        let va = graph_value_at(&self.series, x_series, k, ca);
                        let vb = graph_value_at(&self.series, x_series, k, cb);
                        let unit = self
                            .graph_units
                            .get(k)
                            .map(|s| s.as_str())
                            .unwrap_or("");
                        let dec = pair_dec(k);
                        if let (Some(va), Some(vb)) = (va, vb) {
                            let dv = vb - va;
                            let dv_txt = if dv >= 0.0 {
                                format!("+{}", fmt_axis_num(dv, dec, 3))
                            } else {
                                fmt_axis_num(dv, dec, 3)
                            };
                            read_lines.push((
                                Some(color),
                                format!(
                                    "{}  {} → {}  Δ {} {unit}",
                                    truncate(&k.sig_name, 18),
                                    fmt_axis_num(va, dec, 3),
                                    fmt_axis_num(vb, dec, 3),
                                    dv_txt
                                ),
                            ));
                        } else {
                            read_lines.push((
                                Some(color),
                                format!("{}  —", truncate(&k.sig_name, 18)),
                            ));
                        }
                    }
                }
                _ => {
                    read_lines.push((
                        Some(dim()),
                        "单击子图放置 A / B 光标，或拖拽竖线移动".to_string(),
                    ));
                }
            }
        } else {
            let pinned = self.graph_cursor_a;
            let read_x = pinned.or(hover_x_val);
            if let Some(rx) = read_x {
                let head = if pinned.is_some() {
                    format!("光标 A  {}", x_txt(rx))
                } else {
                    x_txt(rx)
                };
                read_lines.push((
                    Some(if pinned.is_some() { warn() } else { dim() }),
                    head,
                ));
                if self.graph_show_values || pinned.is_some() {
                    for k in visible {
                        let color = self.graph_color(k);
                        let unit = self
                            .graph_units
                            .get(k)
                            .map(|s| s.as_str())
                            .unwrap_or("");
                        let dec = pair_dec(k);
                        let val = graph_value_at(&self.series, x_series, k, rx);
                        let text = match val {
                            Some(v) => format!(
                                "{}  {} {unit}",
                                truncate(&k.sig_name, 18),
                                fmt_axis_num(v, dec, 3)
                            ),
                            None => format!("{}  —", truncate(&k.sig_name, 18)),
                        };
                        read_lines.push((Some(color), text));
                    }
                }
            }
        }
        self.graph_readout_visible = !read_lines.is_empty();
        if !read_lines.is_empty() {
            let char_w = axis_fs * 0.6286;
            let line_h = axis_fs * 1.43;
            let max_chars = ((readout_area_w - 44.0) / char_w).max(16.0) as usize;
            let lines: Vec<(Option<Color32>, String)> = read_lines
                .iter()
                .map(|(c, s)| (*c, truncate(s, max_chars)))
                .collect();
            let widest = lines
                .iter()
                .map(|(_, s)| s.chars().count())
                .max()
                .unwrap_or(0);
            let box_w = (widest as f32 * char_w + 28.0).min(readout_area_w - 16.0);
            let box_h = lines.len() as f32 * line_h + 8.0;
            let max_x = (readout_area_w - box_w - 2.0).max(2.0);
            let max_y = (readout_area_h - box_h - 2.0).max(2.0);
            self.graph_readout_pos.x = self.graph_readout_pos.x.clamp(2.0, max_x);
            self.graph_readout_pos.y = self.graph_readout_pos.y.clamp(2.0, max_y);
            self.graph_readout_size = egui::vec2(box_w, box_h);
            let bx = readout_area_min.x + self.graph_readout_pos.x;
            let by = readout_area_min.y + self.graph_readout_pos.y;
            let brect =
                egui::Rect::from_min_size(egui::pos2(bx, by), egui::vec2(box_w, box_h));
            painter.rect_filled(brect, CornerRadius::same(3), pal().readout_bg);
            painter.rect_stroke(
                brect,
                CornerRadius::same(3),
                Stroke::new(1.0, border()),
                egui::StrokeKind::Inside,
            );
            let mut ty = by + 4.0;
            let sw = (axis_fs * 0.67).max(5.0);
            for (ci, (color, text)) in lines.iter().enumerate() {
                let tx = bx + 8.0;
                if ci > 0 {
                    if let Some(c) = color {
                        painter.rect_filled(
                            egui::Rect::from_min_size(
                                egui::pos2(tx, ty + (line_h - sw) * 0.5),
                                egui::vec2(sw, sw),
                            ),
                            CornerRadius::same(1),
                            *c,
                        );
                    }
                }
                painter.text(
                    egui::pos2(tx + sw + 5.0, ty),
                    egui::Align2::LEFT_TOP,
                    text,
                    FontId::monospace(axis_fs),
                    color.unwrap_or(fg()),
                );
                ty += line_h;
            }
        }

        let focus = hovered_plot.and_then(|i| visible.get(i).cloned());
        self.plot_ui_context_menu(response, visible, focus);
    }

    fn buses_label(&self, channel: u8) -> String {
        self.project
            .buses
            .iter()
            .find(|b| b.channel == channel)
            .map(|b| b.name.clone())
            .unwrap_or_else(|| format!("CH{channel}"))
    }

    fn rebuild_catalog_visible(&mut self) {
        self.catalog_dirty = false;
        let filter = self.catalog_filter.trim().to_lowercase();
        self.catalog_visible = self
            .catalog
            .iter()
            .enumerate()
            .filter(|(_, info)| {
                filter.is_empty()
                    || info.key.sig_name.to_lowercase().contains(&filter)
                    || info.sig_comment.to_lowercase().contains(&filter)
                    || info.key.msg_name.to_lowercase().contains(&filter)
                    || info.bus_name.to_lowercase().contains(&filter)
            })
            .map(|(i, _)| i)
            .collect();
    }

    // ---------- statistics window ----------

    fn stats_window(&mut self, ui: &mut egui::Ui) {
        let Some(log) = &self.log else {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(bg()))
                .show(ui, |ui| {
                    ui.add_space(((ui.available_height() - 58.0) * 0.45).max(0.0));
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("尚未加载日志").color(weak()));
                        ui.add_space(8.0);
                        if flat_btn(ui, "打开日志…", true).clicked() {
                            self.open_log();
                        }
                    });
                });
            return;
        };
        egui::Panel::top("stats_top")
            .frame(
                egui::Frame::new()
                    .fill(header_bg())
                    .inner_margin(Margin::symmetric(10, 6)),
            )
            .show(ui, |ui| {
                // 单行截断而非换行：窗口被压矮时顶部信息条保持两行高，不撑高窗口内容最小高度
                ui.horizontal(|ui| {
                    let full_path = log
                        .sources
                        .iter()
                        .map(|s| s.path.display().to_string())
                        .collect::<Vec<_>>()
                        .join("\n");
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("文件  {}", log.display_name())).strong(),
                        )
                        .truncate(),
                    )
                    .on_hover_text(full_path);
                    let src_note = if log.sources.len() > 1 {
                        format!("（{} 个源）", log.sources.len())
                    } else {
                        String::new()
                    };
                    let info = format!(
                        "格式 {}{src_note}  ·  时长 {:.3} s  ·  总帧数 {}",
                        log.format,
                        log.t_end - log.t0,
                        log.frames.len()
                    );
                    ui.add(egui::Label::new(RichText::new(&info).color(weak())).truncate())
                        .on_hover_text(info);
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("CAN {} 帧", log.total_can)).color(ok_green()));
                    ui.label(RichText::new(format!("ETH {} 帧", log.total_eth)).color(accent()));
                    ui.label(
                        RichText::new(format!("错误 {} 帧", log.total_err)).color(err_red()),
                    );
                    ui.label(
                        RichText::new(format!("标识符种类 {}", log.stat_rows.len())).color(weak()),
                    );
                });
            });
        let rows = &log.stat_rows;
        let ch_rows = &log.channel_stats;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(bg()).inner_margin(Margin::same(0)))
            .show(ui, |ui| {
                let avail_w = ui.available_width();
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.label(RichText::new("通道 Busload").strong().color(weak()).size(12.0));
                    ui.label(
                        RichText::new("按日志帧实际长度估算，位填充 ×1.1，错误帧不计")
                            .color(weak())
                            .size(11.0),
                    );
                });
                ui.add_space(2.0);
                // TableBuilder 列宽在 egui sizing pass 后会收缩并持久化，内容最小宽度可能超过窄窗格；
                // 水平 ScrollArea 只对外报告可用宽度，窄时出横向滚动条，避免把窗口撑出窗格压住相邻窗口
                egui::ScrollArea::horizontal()
                    .id_salt("stats_ch_hscroll")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.set_min_width(avail_w);
                        ui.set_max_width(avail_w.max(666.0));
                        let table = TableBuilder::new(ui)
                            .id_salt("stats_ch_table")
                            .striped(true)
                            .resizable(true)
                            .cell_layout(Layout::left_to_right(Align::Center))
                            .max_scroll_height(
                                (24.0 + ch_rows.len() as f32 * 22.0 + 2.0).min(140.0),
                            )
                            .column(Column::initial(52.0).at_least(24.0).clip(true))
                            .column(Column::initial(100.0).at_least(40.0).clip(true))
                            .column(Column::initial(122.0).at_least(44.0).clip(true))
                            .column(Column::initial(70.0).at_least(32.0).clip(true))
                            .column(Column::initial(184.0).at_least(60.0).clip(true))
                            .column(Column::remainder().at_least(60.0).clip(true));
                        table
                            .header(24.0, |mut header| {
                                for h in ["CH", "总线", "类型", "帧数", "比特率", "Busload"] {
                                    header.col(|ui| {
                                        ui.label(
                                            RichText::new(h).strong().color(weak()).size(12.0),
                                        );
                                    });
                                }
                            })
                            .body(|body| {
                                body.rows(22.0, ch_rows.len(), |mut row| {
                                    let r = &ch_rows[row.index()];
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(format!("{}", r.channel))
                                                .monospace()
                                                .size(12.5),
                                        );
                                    });
                                    row.col(|ui| {
                                        ui.add(
                                            egui::Label::new(RichText::new(&r.bus_name).size(12.5))
                                                .truncate(),
                                        )
                                        .on_hover_text(&r.tooltip);
                                    });
                                    row.col(|ui| {
                                        ui.label(RichText::new(&r.kind_label).size(12.5));
                                    });
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(format!("{}", r.frames))
                                                .monospace()
                                                .size(12.5),
                                        );
                                    });
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(&r.bitrate_label)
                                                .monospace()
                                                .size(12.0),
                                        )
                                        .on_hover_text(&r.tooltip);
                                    });
                                    row.col(|ui| {
                                        let text = match r.load_pct {
                                            Some(p) if r.approx => format!("{:.2}% ≈", p),
                                            Some(p) => format!("{:.2}%", p),
                                            None => "—".into(),
                                        };
                                        let color = if r.load_pct.is_none() {
                                            weak()
                                        } else {
                                            ui.visuals().text_color()
                                        };
                                        ui.label(RichText::new(text).monospace().size(12.5).color(color))
                                            .on_hover_text(&r.tooltip);
                                    });
                                });
                            });
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.label(RichText::new("按报文统计").strong().color(weak()).size(12.0));
                });
                ui.add_space(2.0);
                // TableBuilder 列宽在 egui sizing pass 后会收缩并持久化，内容最小宽度可能超过窄窗格；
                // 水平 ScrollArea 只对外报告可用宽度，窄时出横向滚动条，避免把窗口撑出窗格压住相邻窗口
                egui::ScrollArea::horizontal()
                    .id_salt("stats_table_hscroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let avail_h = ui.available_height();
                        ui.set_min_width(avail_w);
                        ui.set_max_width(avail_w.max(678.0));
                        let table = TableBuilder::new(ui)
                            .id_salt("stats_table")
                            .striped(true)
                            .resizable(true)
                            .cell_layout(Layout::left_to_right(Align::Center))
                            .max_scroll_height(avail_h)
                            .column(Column::initial(52.0).at_least(24.0).clip(true))
                            .column(Column::initial(100.0).at_least(34.0).clip(true))
                            .column(Column::initial(96.0).at_least(38.0).clip(true))
                            .column(Column::remainder().at_least(52.0).clip(true))
                            .column(Column::initial(90.0).at_least(32.0).clip(true))
                            .column(Column::initial(110.0).at_least(36.0).clip(true))
                            .column(Column::initial(90.0).at_least(36.0).clip(true))
                            .column(Column::initial(88.0).at_least(40.0).clip(true));
                        table
                            .header(26.0, |mut header| {
                                for h in [
                                    "CH",
                                    "总线",
                                    "ID",
                                    "报文名",
                                    "帧数",
                                    "速率(帧/s)",
                                    "平均长度",
                                    "负载(%)",
                                ] {
                                    header.col(|ui| {
                                        ui.label(
                                            RichText::new(h).strong().color(weak()).size(12.0),
                                        );
                                    });
                                }
                            })
                            .body(|body| {
                                body.rows(22.0, rows.len(), |mut row| {
                                    let r = &rows[row.index()];
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(format!("{}", r.channel))
                                                .monospace()
                                                .size(12.5),
                                        );
                                    });
                                    row.col(|ui| {
                                        ui.label(RichText::new(&r.bus_name).size(12.5));
                                    });
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(&r.id_label).monospace().size(12.5),
                                        );
                                    });
                                    row.col(|ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&r.msg_name).size(12.5),
                                            )
                                            .truncate(),
                                        );
                                    });
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(format!("{}", r.count))
                                                .monospace()
                                                .size(12.5),
                                        );
                                    });
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(format!("{:.2}", r.rate))
                                                .monospace()
                                                .size(12.5),
                                        );
                                    });
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(format!("{:.1}", r.avg_dlc))
                                                .monospace()
                                                .size(12.5),
                                        );
                                    });
                                    row.col(|ui| {
                                        let text = match r.load_pct {
                                            Some(p) => format!("{:.2}", p),
                                            None => "—".into(),
                                        };
                                        ui.label(RichText::new(text).monospace().size(12.5));
                                    });
                                });
                            });
                    });
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // eframe 首帧渲染后才显示窗口；刚显示时 DWM 尚未合成，标题栏主题写入会丢失，启动后 1.5s 内按间隔补发
        let t = ui.ctx().input(|i| i.time);
        self.theme_resend_frames = self.theme_resend_frames.saturating_add(1);
        let resend = self.theme_resend_frames <= 4
            || (t <= 1.5 && (self.theme_resend_t < 0.0 || t - self.theme_resend_t >= 0.25));
        if resend {
            self.theme_resend_t = t;
            let st = if self.ui_theme == UiTheme::Light {
                egui::SystemTheme::Light
            } else {
                egui::SystemTheme::Dark
            };
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::SetTheme(st));
            if t <= 1.5 {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
            }
        }
        self.poll_load_job(ui.ctx());
        self.main_top(ui);
        self.main_status(ui);
        if let Some((d, l, n)) = self.deferred_layout {
            ui.ctx().request_repaint();
            if n == 0 {
                self.deferred_layout = None;
                self.pending_layout = Some((d, l));
            } else {
                self.deferred_layout = Some((d, l, n - 1));
            }
        }
        self.mdi_area(ui);
        let drop_ctx = ui.ctx().clone();
        self.handle_external_file_drops(&drop_ctx, self.active_desktop);
        self.detached_viewports(ui);
        if self.mdi_layout_dirty && !ui.ctx().input(|i| i.pointer.primary_down()) {
            self.mdi_layout_dirty = false;
            self.save_settings();
        }
        self.rename_desktop_dialog(ui.ctx());
        self.log_sources_dialog(ui.ctx());
        self.converter_dialog(ui.ctx());
        self.about_dialog(ui.ctx());
        self.load_progress_dialog(ui.ctx());
        self.show_toast(ui.ctx());
        if self.debug_layout_menu {
            let pop_frame = egui::Frame::popup(ui.style());
            egui::Window::new("布局")
                .id(egui::Id::new("debug_layout_menu"))
                .title_bar(false)
                .resizable(false)
                .movable(false)
                .order(egui::Order::Foreground)
                .fixed_pos(egui::pos2(150.0, 34.0))
                .frame(pop_frame)
                .show(ui.ctx(), |ui| {
                    self.layout_menu_body(ui);
                });
        }
        if let Some(p) = self.shot_path.clone() {
            let ctx = ui.ctx().clone();
            self.shot_frames += 1;
            ctx.request_repaint();
            if self.shot_frames == 12 {
                let done = self.shot_done.clone();
                let ctx2 = ctx.clone();
                ctx.request_screenshot(move |img| {
                    let _ = write_bmp(&p, &img);
                    done.store(true, Ordering::SeqCst);
                    ctx2.request_repaint();
                });
            } else if self.shot_frames > 12 && self.shot_done.load(Ordering::SeqCst) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

fn write_bmp(path: &std::path::Path, img: &egui::ColorImage) -> std::io::Result<()> {
    use std::io::Write;
    let [w, h] = img.size();
    let row_stride = (w * 4 + 3) & !3;
    let data_size = row_stride * h;
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    f.write_all(b"BM")?;
    f.write_all(&((54 + data_size) as u32).to_le_bytes())?;
    f.write_all(&0u32.to_le_bytes())?;
    f.write_all(&54u32.to_le_bytes())?;
    f.write_all(&40u32.to_le_bytes())?;
    f.write_all(&(w as i32).to_le_bytes())?;
    f.write_all(&(-(h as i32)).to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&32u16.to_le_bytes())?;
    f.write_all(&0u32.to_le_bytes())?;
    f.write_all(&(data_size as u32).to_le_bytes())?;
    for _ in 0..4 {
        f.write_all(&0u32.to_le_bytes())?;
    }
    let px = img.pixels();
    let mut row = vec![0u8; row_stride];
    for y in 0..h {
        for x in 0..w {
            let c = px[y * w + x];
            row[x * 4] = c.b();
            row[x * 4 + 1] = c.g();
            row[x * 4 + 2] = c.r();
            row[x * 4 + 3] = c.a();
        }
        f.write_all(&row)?;
    }
    f.flush()
}

impl Drop for App {
    fn drop(&mut self) {
        if let Some(job) = self.load_job.take() {
            job.cancel.store(true, Ordering::Relaxed);
        }
        self.save_settings();
    }
}

fn norm_path(p: &Path) -> PathBuf {
    let c = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    PathBuf::from(c.to_string_lossy().replace('\\', "/").to_lowercase())
}

fn is_supported_log_path(p: &Path) -> bool {
    matches!(
        p.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .as_deref(),
        Some("asc" | "blf" | "csv" | "pcap" | "pcapng" | "cap")
    )
}

#[cfg(target_os = "windows")]
fn external_cursor_egui_pos(ctx: &egui::Context) -> Option<egui::Pos2> {
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    extern "system" {
        fn GetCursorPos(lp_point: *mut Point) -> i32;
    }
    let mut p = Point { x: 0, y: 0 };
    if unsafe { GetCursorPos(&mut p) } == 0 {
        return None;
    }
    let ppp = ctx.pixels_per_point();
    let inner = ctx.input(|i| i.viewport().inner_rect);
    // 外部 OLE 拖放没有鼠标移动事件，只能主动取系统光标并换算成 egui 客户区坐标
    let origin = inner.map(|r| r.min).unwrap_or(egui::Pos2::ZERO);
    Some(egui::pos2(
        p.x as f32 / ppp - origin.x,
        p.y as f32 / ppp - origin.y,
    ))
}

#[cfg(not(target_os = "windows"))]
fn external_cursor_egui_pos(ctx: &egui::Context) -> Option<egui::Pos2> {
    ctx.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.latest_pos()))
}

fn paint_drop_overlay(
    ctx: &egui::Context,
    rect: egui::Rect,
    salt: impl std::hash::Hash + std::fmt::Debug,
    title: &str,
    sub: &str,
) {
    let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new(("drop_overlay", salt)));
    let p = ctx.layer_painter(layer);
    let a = accent();
    let fill = Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), 36);
    p.rect(
        rect.shrink(1.0),
        CornerRadius::same(8),
        fill,
        Stroke::new(2.0, a),
        egui::StrokeKind::Inside,
    );
    let center = rect.center();
    p.text(
        egui::pos2(center.x, center.y - 11.0),
        egui::Align2::CENTER_CENTER,
        title,
        FontId::proportional(16.0),
        fg(),
    );
    if !sub.is_empty() {
        p.text(
            egui::pos2(center.x, center.y + 14.0),
            egui::Align2::CENTER_CENTER,
            sub,
            FontId::proportional(12.5),
            fg(),
        );
    }
}

fn paint_drag_ghost(ctx: &egui::Context, pos: egui::Pos2, text: &str) {
    let layer = egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("signal_drag_ghost"));
    let p = ctx.layer_painter(layer);
    let galley = p.layout_no_wrap(text.to_owned(), FontId::proportional(12.0), fg());
    let pad = egui::vec2(8.0, 4.0);
    let rect = egui::Rect::from_min_size(
        pos + egui::vec2(14.0, 16.0),
        galley.size() + pad * 2.0,
    );
    p.rect(
        rect,
        CornerRadius::same(6),
        header_bg(),
        Stroke::new(1.0, accent()),
        egui::StrokeKind::Inside,
    );
    p.galley(rect.min + pad, galley, fg());
}

fn compute_stat_rows(
    log: &mut LoadedLog,
    dbs: &HashMap<u8, Arc<Database>>,
    buses: &[BusConfig],
    cancel: Option<&AtomicBool>,
) -> bool {
        let duration = (log.t_end - log.t0).max(1e-9);
        let db_map: HashMap<u8, &Arc<Database>> = dbs.iter().map(|(k, v)| (*k, v)).collect();

        #[derive(Clone)]
        struct ChanRate {
            bus_name: String,
            kind: Option<BusKind>,
            nominal: Option<u32>,
            data: Option<u32>,
        }
        let mut channels: HashMap<u8, ChanRate> = HashMap::new();
        for b in buses {
            if b.kind == BusKind::Eth {
                continue;
            }
            let db = db_map.get(&b.channel).map(|a| a.as_ref());
            channels.insert(
                b.channel,
                ChanRate {
                    bus_name: b.name.clone(),
                    kind: Some(b.kind),
                    nominal: db.and_then(|d| d.nominal_bitrate()),
                    data: db.and_then(|d| d.data_bitrate()),
                },
            );
        }
        let ensure_channel = |ch: u8, channels: &mut HashMap<u8, ChanRate>| {
            channels.entry(ch).or_insert_with(|| {
                let db = db_map.get(&ch).map(|a| a.as_ref());
                ChanRate {
                    bus_name: format!("CH{ch}"),
                    kind: None,
                    nominal: db.and_then(|d| d.nominal_bitrate()),
                    data: db.and_then(|d| d.data_bitrate()),
                }
            });
        };

        #[derive(Default)]
        struct Acc {
            count: usize,
            dlc_sum: usize,
            time_sum: f64,
            has_rate: bool,
        }
        #[derive(Default)]
        struct ChAcc {
            frames: usize,
            time_sum: f64,
            approx: bool,
            any_fd: bool,
        }
        let mut map: HashMap<(u8, u32, bool), Acc> = HashMap::new();
        let mut ch_acc: HashMap<u8, ChAcc> = HashMap::new();
        let mut eth: HashMap<u8, (usize, usize)> = HashMap::new();
        for (fi, frame) in log.frames.iter().enumerate() {
            if fi & 0x3FFFF == 0 {
                if let Some(c) = cancel {
                    if c.load(Ordering::Relaxed) {
                        return false;
                    }
                }
            }
            match frame {
                Frame::Can(f) => {
                    ensure_channel(f.channel, &mut channels);
                    let cr = &channels[&f.channel];
                    let bits =
                        busload::frame_bits(f.extended, f.fd, f.brs, f.data.len());
                    let ft = busload::frame_time(
                        bits,
                        cr.nominal.map(|v| v as f64),
                        cr.data.map(|v| v as f64),
                    );
                    let ca = ch_acc.entry(f.channel).or_default();
                    ca.frames += 1;
                    ca.any_fd |= f.fd;
                    let e = map.entry((f.channel, f.id, f.extended)).or_default();
                    e.count += 1;
                    e.dlc_sum += f.data.len();
                    if let Some((t, approx)) = ft {
                        e.time_sum += t;
                        e.has_rate = true;
                        ca.time_sum += t;
                        ca.approx |= approx;
                    }
                }
                Frame::Eth(e) => {
                    let a = eth.entry(e.channel).or_insert((0, 0));
                    a.0 += 1;
                    a.1 += e.bytes.len();
                }
                Frame::Error(_) => {}
            }
        }

        let bus_name_of = |ch: u8| -> String {
            channels
                .get(&ch)
                .map(|c| c.bus_name.clone())
                .unwrap_or_else(|| format!("CH{ch}"))
        };

        let mut channel_stats: Vec<ChannelStat> = Vec::new();
        for (&ch, cr) in &channels {
            let ca = ch_acc.get(&ch);
            let frames = ca.map(|c| c.frames).unwrap_or(0);
            let approx = ca.map(|c| c.approx).unwrap_or(false);
            let is_fd =
                matches!(cr.kind, Some(BusKind::CanFd)) || ca.map(|c| c.any_fd).unwrap_or(false);
            let kind_label = match cr.kind {
                Some(k) => k.label().to_string(),
                None if is_fd => "CAN FD（未配置）".into(),
                None => "CAN（未配置）".into(),
            };
            let bitrate_label = match (cr.nominal, cr.data) {
                (None, _) => "—".into(),
                (Some(n), Some(d)) if is_fd => {
                    format!("{} / {}", busload::format_bitrate(n), busload::format_bitrate(d))
                }
                (Some(n), _) => busload::format_bitrate(n),
            };
            let load_pct = cr
                .nominal
                .map(|_| ca.map(|c| c.time_sum).unwrap_or(0.0) / duration * 100.0);
            let mut tips = vec![
                "按日志帧实际长度累计：位填充按 ×1.1 估算，错误帧不计，时间基准为日志总时长"
                    .to_string(),
            ];
            if cr.nominal.is_none() {
                tips.push("未找到波特率：DBC 需声明 BS_ 或 Baudrate 属性".to_string());
            }
            if approx {
                tips.push("缺少 CAN FD 数据波特率，数据段按标称波特率估算".to_string());
            }
            if matches!(cr.kind, None) {
                tips.push("该通道未在工程中配置，总线名与 DBC 可能缺失".to_string());
            }
            channel_stats.push(ChannelStat {
                channel: ch,
                bus_name: cr.bus_name.clone(),
                kind_label,
                frames,
                bitrate_label,
                load_pct,
                approx,
                tooltip: tips.join("\n"),
            });
        }
        channel_stats.sort_by_key(|c| c.channel);

        let mut rows: Vec<StatRow> = map
            .into_iter()
            .map(|((channel, id, extended), acc)| {
                let msg_name = db_map
                    .get(&channel)
                    .and_then(|db| db.message(id, extended))
                    .map(|m| m.name.clone())
                    .unwrap_or_else(|| "(未定义)".into());
                let id_label = if extended {
                    format!("{:08X}", id)
                } else {
                    format!("{:03X}", id)
                };
                StatRow {
                    channel,
                    bus_name: bus_name_of(channel),
                    id_label,
                    msg_name,
                    count: acc.count,
                    rate: acc.count as f64 / duration,
                    avg_dlc: acc.dlc_sum as f64 / acc.count.max(1) as f64,
                    load_pct: acc.has_rate.then(|| acc.time_sum / duration * 100.0),
                }
            })
            .collect();
        for (channel, (count, byte_sum)) in eth {
            let bus_name = buses
                .iter()
                .find(|b| b.channel == channel && b.kind == BusKind::Eth)
                .or_else(|| buses.iter().find(|b| b.channel == channel))
                .map(|b| b.name.clone())
                .unwrap_or_else(|| format!("CH{channel}"));
            rows.push(StatRow {
                channel,
                bus_name,
                id_label: "ETH".into(),
                msg_name: "以太网帧".into(),
                count,
                rate: count as f64 / duration,
                avg_dlc: byte_sum as f64 / count.max(1) as f64,
                load_pct: None,
            });
        }
        rows.sort_by(|a, b| {
            a.channel
                .cmp(&b.channel)
                .then(b.count.cmp(&a.count))
                .then(a.id_label.cmp(&b.id_label))
        });
        if let Some(c) = cancel {
            if c.load(Ordering::Relaxed) {
                return false;
            }
        }
        log.stat_rows = rows;
        log.channel_stats = channel_stats;
        log.stats_ready = true;
        true
}

fn build_merged_log(paths: &[PathBuf]) -> Result<LoadedLog, String> {
    let mut parsed_list: Vec<(PathBuf, log::ParsedLog)> = Vec::with_capacity(paths.len());
    for p in paths {
        let parsed = log::parse_file(p).map_err(|e| {
            format!(
                "{}：{}",
                p.file_name().unwrap_or_default().to_string_lossy(),
                e
            )
        })?;
        parsed_list.push((p.clone(), log::normalize(parsed)));
    }
    Ok(merge_parsed_logs_inner(parsed_list, None, None)
        .unwrap_or_else(|e| panic!("merge without cancel failed: {e}")))
}

#[derive(Clone, Copy)]
struct HeapItem {
    ts: f64,
    src: usize,
    seq: usize,
}

impl PartialEq for HeapItem {
    fn eq(&self, other: &Self) -> bool {
        self.ts.partial_cmp(&other.ts) == Some(std::cmp::Ordering::Equal)
            && self.src == other.src
            && self.seq == other.seq
    }
}

impl Eq for HeapItem {}

impl PartialOrd for HeapItem {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HeapItem {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .ts
            .partial_cmp(&self.ts)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| other.src.cmp(&self.src))
            .then_with(|| other.seq.cmp(&self.seq))
    }
}

struct MergeSource {
    iter: std::vec::IntoIter<Frame>,
    current: Option<Frame>,
    seq: usize,
}

fn merge_parsed_logs_inner(
    parsed_list: Vec<(PathBuf, log::ParsedLog)>,
    progress: Option<&dyn Fn(usize, usize)>,
    cancel: Option<&AtomicBool>,
) -> Result<LoadedLog, String> {
    let is_abs = |p: &log::ParsedLog| {
        matches!(p.base_unix, Some(b) if b.is_finite() && b.abs() > 1.0e8)
    };
    let any_abs = parsed_list.iter().any(|(_, p)| is_abs(p));
    let mixed = any_abs && parsed_list.iter().any(|(_, p)| !is_abs(p));
    let all_relative = !any_abs && parsed_list.len() > 1;
    let mut abs_origin = f64::INFINITY;
    if any_abs {
        for (_, p) in &parsed_list {
            if is_abs(p) {
                abs_origin = abs_origin.min(p.base_unix.unwrap_or(0.0));
            }
        }
    }
    if !abs_origin.is_finite() {
        abs_origin = 0.0;
    }
    let mut warnings: Vec<String> = Vec::new();
    if mixed {
        warnings.push(
            "同时包含绝对时间与相对时间日志：相对时间日志按合并时间轴起点 0 对齐".into(),
        );
    } else if all_relative {
        warnings.push(
            "多个日志均为相对时间（不含日期），无法按真实录制时间排序，按各自相对时间叠加显示".into(),
        );
    }
    let mut sources: Vec<LoadSourceMeta> = Vec::new();
    let mut frames_by_src: Vec<Vec<Frame>> = Vec::with_capacity(parsed_list.len());
    let mut total_can = 0usize;
    let mut total_eth = 0usize;
    let mut total_err = 0usize;
    let mut total_frames = 0usize;
    let mut channel_counts: HashMap<u8, usize> = HashMap::new();
    for (idx, (path, parsed)) in parsed_list.into_iter().enumerate() {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let abs = is_abs(&parsed);
        let format = parsed.format;
        let src_warnings = parsed.warnings;
        let base_abs = parsed.base_unix;
        let mut frames = parsed.frames;
        let fmin = frames
            .iter()
            .map(|f| f.ts())
            .fold(f64::INFINITY, f64::min);
        let fmax = frames
            .iter()
            .map(|f| f.ts())
            .fold(f64::NEG_INFINITY, f64::max);
        let shift = if abs {
            base_abs.unwrap_or(0.0) - abs_origin
        } else if fmin.is_finite() {
            -fmin
        } else {
            0.0
        };
        let start = if frames.is_empty() {
            0.0
        } else {
            (fmin + shift).max(0.0)
        };
        let end = if frames.is_empty() {
            0.0
        } else {
            (fmax + shift).max(start)
        };
        let (mut can, mut eth, mut err) = (0usize, 0usize, 0usize);
        let mut is_sorted = true;
        let mut prev_ts = f64::NEG_INFINITY;
        for f in &mut frames {
            *channel_counts.entry(f.channel()).or_insert(0) += 1;
            match f {
                Frame::Can(c) => {
                    can += 1;
                    c.ts = (c.ts + shift).max(0.0);
                    if c.ts < prev_ts {
                        is_sorted = false;
                    }
                    prev_ts = c.ts;
                }
                Frame::Eth(e) => {
                    eth += 1;
                    e.ts = (e.ts + shift).max(0.0);
                    if e.ts < prev_ts {
                        is_sorted = false;
                    }
                    prev_ts = e.ts;
                }
                Frame::Error(e) => {
                    err += 1;
                    e.ts = (e.ts + shift).max(0.0);
                    if e.ts < prev_ts {
                        is_sorted = false;
                    }
                    prev_ts = e.ts;
                }
            }
        }
        if !is_sorted {
            frames.sort_by(|a, b| {
                a.ts()
                    .partial_cmp(&b.ts())
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        total_can += can;
        total_eth += eth;
        total_err += err;
        total_frames += frames.len();
        for w in &src_warnings {
            if warnings.len() < 200 {
                warnings.push(format!("{name}：{w}"));
            }
        }
        sources.push(LoadSourceMeta {
            path,
            format,
            warnings: src_warnings,
            frame_count: can + eth + err,
            total_can: can,
            total_eth: eth,
            total_err: err,
            start,
            end,
            unix_start: if abs { Some(abs_origin + start) } else { None },
            relative: !abs,
        });
        frames_by_src.push(frames);
        let _ = idx;
    }
    let mut abs_src: Vec<(usize, f64, f64)> = sources
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.relative)
        .map(|(i, s)| (i, s.start, s.end))
        .collect();
    abs_src.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    for pair in abs_src.windows(2) {
        let (ia, _, ea) = pair[0];
        let (ib, sb, _) = pair[1];
        if sb < ea - 1e-6 && sources[ib].frame_count > 0 && sources[ia].frame_count > 0 {
            let ov = (ea - sb).max(0.0);
            let na = sources[ia]
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            let nb = sources[ib]
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            warnings.push(format!(
                "日志源时间重叠：{na} 与 {nb} 重叠约 {ov:.3} 秒（帧全部保留，按时间合并）"
            ));
        }
    }

    let (frames, frame_source): (Vec<Frame>, Vec<u16>) = if frames_by_src.len() <= 1 {
        let frames = frames_by_src.pop().unwrap_or_default();
        let n = frames.len();
        (frames, vec![0u16; n])
    } else {
        let mut srcs: Vec<MergeSource> = Vec::with_capacity(frames_by_src.len());
        let mut heap: std::collections::BinaryHeap<HeapItem> = std::collections::BinaryHeap::new();
        for (src, v) in frames_by_src.into_iter().enumerate() {
            let mut iter = v.into_iter();
            let current = iter.next();
            if let Some(f) = &current {
                heap.push(HeapItem {
                    ts: f.ts(),
                    src,
                    seq: 0,
                });
            }
            srcs.push(MergeSource {
                iter,
                current,
                seq: 0,
            });
        }
        let mut frames: Vec<Frame> = Vec::with_capacity(total_frames);
        let mut frame_source: Vec<u16> = Vec::with_capacity(total_frames);
        if let Some(cb) = progress {
            cb(0, total_frames);
        }
        let mut merged = 0usize;
        while let Some(item) = heap.pop() {
            let src_idx = item.src;
            let Some(frame) = srcs[src_idx].current.take() else {
                continue;
            };
            frames.push(frame);
            frame_source.push(src_idx.min(u16::MAX as usize) as u16);
            merged += 1;
            if let Some(next) = srcs[src_idx].iter.next() {
                srcs[src_idx].seq += 1;
                let seq = srcs[src_idx].seq;
                let ts = next.ts();
                srcs[src_idx].current = Some(next);
                heap.push(HeapItem {
                    ts,
                    src: src_idx,
                    seq,
                });
            }
            if merged & 0x3FFFF == 0 {
                if let Some(c) = cancel {
                    if c.load(Ordering::Relaxed) {
                        return Err(log::LOAD_CANCELLED.to_string());
                    }
                }
                if let Some(cb) = progress {
                    cb(merged, total_frames);
                }
            }
        }
        if let Some(c) = cancel {
            if c.load(Ordering::Relaxed) {
                return Err(log::LOAD_CANCELLED.to_string());
            }
        }
        if let Some(cb) = progress {
            cb(merged, total_frames);
        }
        (frames, frame_source)
    };

    let t0 = frames.first().map(|f| f.ts()).unwrap_or(0.0);
    let t_end = frames.last().map(|f| f.ts()).unwrap_or(t0);
    let format = if sources.len() <= 1 {
        sources.first().map(|s| s.format).unwrap_or("LOG")
    } else {
        "多源"
    };
    Ok(LoadedLog {
        path: sources.first().map(|s| s.path.clone()).unwrap_or_default(),
        format,
        frames,
        frame_source,
        sources,
        warnings,
        t0,
        base_unix: if any_abs { Some(abs_origin) } else { None },
        t_end,
        stat_rows: Vec::new(),
        channel_stats: Vec::new(),
        total_can,
        total_eth,
        total_err,
        channel_counts,
        stats_ready: false,
    })
}

fn build_merged_log_bg(
    paths: &[PathBuf],
    progress: Arc<std::sync::Mutex<LoadProgress>>,
    cancel: Arc<AtomicBool>,
    dbs: HashMap<u8, Arc<Database>>,
    buses: Vec<BusConfig>,
) -> Result<LoadedLog, String> {
    let sizes: Vec<u64> = paths
        .iter()
        .map(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0))
        .collect();
    let total_bytes: u64 = sizes.iter().sum();
    let file_count = paths.len();
    {
        let mut p = progress.lock().unwrap_or_else(|e| e.into_inner());
        p.stage = "解析日志".into();
        p.file_count = file_count;
        p.total_bytes = total_bytes;
        p.total_bytes_done = 0;
    }
    let mut parsed_list: Vec<(PathBuf, log::ParsedLog)> = Vec::with_capacity(paths.len());
    let mut done_before = 0u64;
    for (i, path) in paths.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(log::LOAD_CANCELLED.to_string());
        }
        let file_name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let file_size = sizes[i];
        {
            let mut p = progress.lock().unwrap_or_else(|e| e.into_inner());
            p.stage = "解析日志".into();
            p.file_index = i + 1;
            p.file_name = file_name.clone();
            p.file_bytes_read = 0;
            p.file_bytes_done = file_size;
            p.file_frames = 0;
            p.total_bytes_done = done_before;
        }
        let prog = {
            let progress = Arc::clone(&progress);
            move |pp: log::ParseProgress| {
                if let Ok(mut p) = progress.lock() {
                    let cap = if file_size == 0 {
                        pp.bytes_total
                    } else {
                        file_size
                    };
                    p.file_bytes_read = pp.bytes_read;
                    p.file_bytes_done = cap;
                    p.file_frames = pp.frames;
                    p.total_bytes_done = done_before + pp.bytes_read.min(cap);
                }
            }
        };
        let parsed = match log::parse_file_with_progress(path, Some(&prog), Some(&cancel)) {
            Ok(parsed) => parsed,
            Err(e) if e == log::LOAD_CANCELLED => return Err(e),
            Err(e) => return Err(format!("{}：{}", file_name, e)),
        };
        done_before += file_size;
        {
            let mut p = progress.lock().unwrap_or_else(|e| e.into_inner());
            p.file_bytes_read = file_size;
            p.total_bytes_done = done_before;
        }
        parsed_list.push((path.clone(), log::normalize(parsed)));
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(log::LOAD_CANCELLED.to_string());
    }
    {
        let mut p = progress.lock().unwrap_or_else(|e| e.into_inner());
        p.stage = "合并时间轴".into();
        p.frames_total = parsed_list.iter().map(|(_, l)| l.frames.len()).sum();
        p.frames_merged = 0;
        p.total_bytes_done = total_bytes;
    }
    let merge_prog = {
        let progress = Arc::clone(&progress);
        move |merged: usize, total: usize| {
            if let Ok(mut p) = progress.lock() {
                p.frames_merged = merged;
                p.frames_total = total;
            }
        }
    };
    let mut log = merge_parsed_logs_inner(parsed_list, Some(&merge_prog), Some(&cancel))?;
    if cancel.load(Ordering::Relaxed) {
        return Err(log::LOAD_CANCELLED.to_string());
    }
    {
        let mut p = progress.lock().unwrap_or_else(|e| e.into_inner());
        p.stage = "统计数据".into();
    }
    if !compute_stat_rows(&mut log, &dbs, &buses, Some(&cancel)) {
        return Err(log::LOAD_CANCELLED.to_string());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(log::LOAD_CANCELLED.to_string());
    }
    if let Ok(mut p) = progress.lock() {
        p.stage = "完成".into();
    }
    Ok(log)
}

#[derive(Clone, Copy)]
struct NumRange {
    lo: f64,
    hi: f64,
    lo_inc: bool,
    hi_inc: bool,
}

impl NumRange {
    fn matches(&self, v: f64) -> bool {
        (if self.lo_inc { v >= self.lo } else { v > self.lo })
            && (if self.hi_inc { v <= self.hi } else { v < self.hi })
    }
}

fn parse_num_range(spec: &str, plain_is_ge: bool) -> Option<NumRange> {
    let s = spec
        .trim()
        .to_lowercase()
        .replace('s', "")
        .replace(' ', "");
    if s.is_empty() {
        return None;
    }
    let parse = |t: &str| t.parse::<f64>().ok();
    if let Some(v) = s.strip_prefix(">=") {
        return parse(v).map(|x| NumRange {
            lo: x,
            hi: f64::INFINITY,
            lo_inc: true,
            hi_inc: false,
        });
    }
    if let Some(v) = s.strip_prefix("<=") {
        return parse(v).map(|x| NumRange {
            lo: f64::NEG_INFINITY,
            hi: x,
            lo_inc: false,
            hi_inc: true,
        });
    }
    if let Some(v) = s.strip_prefix('>') {
        return parse(v).map(|x| NumRange {
            lo: x,
            hi: f64::INFINITY,
            lo_inc: false,
            hi_inc: false,
        });
    }
    if let Some(v) = s.strip_prefix('<') {
        return parse(v).map(|x| NumRange {
            lo: f64::NEG_INFINITY,
            hi: x,
            lo_inc: false,
            hi_inc: false,
        });
    }
    if let Some((a, b)) = s.split_once('-') {
        if !a.is_empty() && !b.is_empty() {
            if let (Ok(a), Ok(b)) = (a.parse::<f64>(), b.parse::<f64>()) {
                return Some(NumRange {
                    lo: a.min(b),
                    hi: a.max(b),
                    lo_inc: true,
                    hi_inc: true,
                });
            }
        }
    }
    parse(&s).map(|x| {
        if plain_is_ge {
            NumRange {
                lo: x,
                hi: f64::INFINITY,
                lo_inc: true,
                hi_inc: false,
            }
        } else {
            NumRange {
                lo: x,
                hi: x,
                lo_inc: true,
                hi_inc: true,
            }
        }
    })
}

fn nearest_x_time(xs: &[(f64, f64)], xv: f64) -> Option<f64> {
    let mut best: Option<(f64, f64)> = None;
    for (t, v) in xs {
        if !v.is_finite() {
            continue;
        }
        let d = (v - xv).abs();
        if best.map(|(bd, _)| d < bd).unwrap_or(true) {
            best = Some((d, *t));
        }
    }
    best.map(|(_, t)| t)
}

fn graph_value_at(
    series: &HashMap<SignalKey, Vec<(f64, f64)>>,
    x_series: Option<&Vec<(f64, f64)>>,
    key: &SignalKey,
    x: f64,
) -> Option<f64> {
    let pts = series.get(key)?;
    if let Some(xs) = x_series {
        let t = nearest_x_time(xs, x)?;
        nearest_value(pts, t)
    } else {
        nearest_value(pts, x)
    }
}

fn nearest_value(pts: &[(f64, f64)], t: f64) -> Option<f64> {
    if pts.is_empty() {
        return None;
    }
    let idx = pts.partition_point(|(pt, _)| *pt < t);
    let mut best: Option<(f64, f64)> = None;
    for j in [idx.saturating_sub(1), idx.min(pts.len() - 1)] {
        let (pt, v) = pts[j];
        if !v.is_finite() {
            continue;
        }
        let d = (pt - t).abs();
        if best.map(|(bd, _)| d < bd).unwrap_or(true) {
            best = Some((d, v));
        }
    }
    best.map(|(_, v)| v)
}

fn truncate(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{cut}…")
    }
}

fn hex_preview(bytes: &[u8], max: usize) -> String {
    let n = bytes.len().min(max);
    let mut s: String = bytes[..n]
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ");
    if bytes.len() > n {
        s.push_str(" …");
    }
    s
}

fn cell_style(frame: &Frame, col: TraceCol, text: &str) -> (FontId, Color32) {
    let mono = FontId::monospace(12.5);
    let prop = FontId::proportional(12.5);
    let chc = channel_color(frame.channel());
    match col {
        TraceCol::Time => (mono, dim()),
        TraceCol::Channel => (mono, chc),
        TraceCol::Dir => match frame {
            Frame::Can(f) => {
                if f.dir_tx == Some(true) {
                    (mono, pal().tx_text)
                } else if f.dir_tx == Some(false) {
                    (mono, pal().rx_text)
                } else {
                    (mono, dim())
                }
            }
            _ => (mono, dim()),
        },
        TraceCol::Kind => match frame {
            Frame::Can(f) => {
                if f.fd {
                    (mono, pal().fd_text)
                } else {
                    (mono, pal().classic_text)
                }
            }
            Frame::Eth(_) => (mono, pal().eth_text),
            Frame::Error(_) => (mono, err_red()),
        },
        TraceCol::Id => {
            if matches!(frame, Frame::Can(_)) {
                (mono, chc)
            } else {
                (mono, dim())
            }
        }
        TraceCol::Name => {
            let color = if text == "(未定义)" {
                weak()
            } else if matches!(frame, Frame::Error(_)) {
                err_red()
            } else {
                fg()
            };
            match frame {
                Frame::Can(_) => (prop, color),
                _ => (mono, color),
            }
        }
        TraceCol::ChannelName => (prop, pal().channel_name_text),
        TraceCol::Len => (mono, dim()),
        TraceCol::Data => (mono, pal().data_text),
        TraceCol::Tp => {
            let color = if text == "—" {
                dim()
            } else if text.contains("无效") || text.contains("孤立") {
                err_red()
            } else if text.starts_with("FF") || text.starts_with("FC") {
                accent()
            } else {
                pal().classic_text
            };
            (mono, color)
        }
        TraceCol::Info => (prop, pal().info_text),
        TraceCol::SrcMac | TraceCol::DstMac | TraceCol::SrcIp | TraceCol::DstIp => {
            (mono, pal().addr_text)
        }
        TraceCol::Vlan
        | TraceCol::EtherType
        | TraceCol::Protocol
        | TraceCol::SrcPort
        | TraceCol::DstPort => (mono, pal().eth_meta_text),
    }
}

fn paint_fit(p: &egui::Painter, cell: egui::Rect, text: &str, font: FontId, color: Color32) {
    if text.is_empty() {
        return;
    }
    let cp = p.with_clip_rect(cell.intersect(p.clip_rect()));
    let g = cp.layout_no_wrap(text.to_string(), font.clone(), color);
    let y = cell.center().y - g.size().y * 0.5;
    if g.size().x <= cell.width() {
        cp.galley(egui::pos2(cell.left(), y), g, color);
    } else {
        let n = text.chars().count();
        let keep = ((cell.width() - 10.0).max(0.0) / g.size().x.max(1.0) * n as f32) as usize;
        let s: String = text
            .chars()
            .take(keep.saturating_sub(1))
            .collect::<String>()
            + "…";
        let g2 = cp.layout_no_wrap(s, font, color);
        cp.galley(egui::pos2(cell.left(), y), g2, color);
    }
}

fn paint_ellipsis(p: &egui::Painter, cell: egui::Rect, text: &str, font: FontId, color: Color32) {
    if text.is_empty() || cell.width() <= 4.0 {
        return;
    }
    let clean: String = text
        .chars()
        .map(|c| {
            if c == '\n' || c == '\r' || c == '\t' {
                ' '
            } else {
                c
            }
        })
        .collect();
    let cp = p.with_clip_rect(cell.intersect(p.clip_rect()));
    let g = cp.layout_no_wrap(clean.clone(), font.clone(), color);
    if g.size().x <= cell.width() {
        cp.galley(egui::pos2(cell.left(), cell.top()), g, color);
    } else {
        let n = clean.chars().count();
        let keep = ((cell.width() - 10.0).max(0.0) / g.size().x.max(1.0) * n as f32) as usize;
        let s: String = clean
            .chars()
            .take(keep.saturating_sub(1))
            .collect::<String>()
            + "…";
        let g2 = cp.layout_no_wrap(s, font, color);
        cp.galley(egui::pos2(cell.left(), cell.top()), g2, color);
    }
}

fn can_id_label(id: u32, extended: bool) -> String {
    if extended {
        format!("{id:08X}")
    } else {
        format!("{id:03X}")
    }
}

fn hex_id_contains(id: u32, extended: bool, needle_lower: &str) -> bool {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let nb = needle_lower.as_bytes();
    if nb.is_empty() {
        return true;
    }
    let mut width = if extended { 8 } else { 3 };
    let mut v = id;
    let mut digits = 1;
    while v >= 16 {
        v >>= 4;
        digits += 1;
    }
    if digits > width {
        width = digits;
    }
    let mut buf = [0u8; 8];
    for (i, slot) in buf.iter_mut().enumerate().take(width) {
        let shift = (width - 1 - i) * 4;
        *slot = HEX[((id >> shift) & 0xF) as usize];
    }
    if nb.len() > width {
        return false;
    }
    buf[..width]
        .windows(nb.len())
        .any(|w| w.eq_ignore_ascii_case(nb))
}

fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn on_accent() -> Color32 {
    if is_light_theme() {
        Color32::WHITE
    } else {
        Color32::from_rgb(10, 24, 46)
    }
}

fn vsep(ui: &mut egui::Ui, h: f32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(7.0, h), Sense::hover());
    ui.painter()
        .vline(r.center().x, r.y_range(), Stroke::new(1.0, pal().border));
}

#[derive(Clone, Copy)]
enum TopIcon {
    Project,
    Log,
    Save,
}

fn paint_top_icon(p: &egui::Painter, c: egui::Pos2, icon: TopIcon, color: Color32) {
    let s = Stroke::new(1.4, color);
    let pt = |dx: f32, dy: f32| egui::pos2(c.x + dx, c.y + dy);
    match icon {
        TopIcon::Project => {
            let r = egui::Rect::from_min_max(pt(-6.0, -2.5), pt(6.0, 5.0));
            p.rect_stroke(r, CornerRadius::same(1), s, egui::StrokeKind::Middle);
            p.line_segment([pt(-6.0, -2.5), pt(-4.5, -5.0)], s);
            p.line_segment([pt(-4.5, -5.0), pt(-0.5, -5.0)], s);
            p.line_segment([pt(-0.5, -5.0), pt(1.0, -2.5)], s);
        }
        TopIcon::Log => {
            let r = egui::Rect::from_min_max(pt(-4.5, -5.5), pt(4.5, 5.5));
            p.rect_stroke(r, CornerRadius::same(1), s, egui::StrokeKind::Middle);
            p.line_segment([pt(-2.2, -2.0), pt(2.2, -2.0)], s);
            p.line_segment([pt(-2.2, 0.5), pt(2.2, 0.5)], s);
            p.line_segment([pt(-2.2, 3.0), pt(1.0, 3.0)], s);
        }
        TopIcon::Save => {
            let r = egui::Rect::from_min_max(pt(-5.5, -5.5), pt(5.5, 5.5));
            p.rect_stroke(r, CornerRadius::same(1), s, egui::StrokeKind::Middle);
            p.line_segment([pt(-2.5, -5.5), pt(-2.5, -2.0)], s);
            p.line_segment([pt(-2.5, -2.0), pt(2.5, -2.0)], s);
            p.line_segment([pt(2.5, -2.0), pt(2.5, -5.5)], s);
            let r2 = egui::Rect::from_min_max(pt(-2.5, 1.5), pt(2.5, 5.5));
            p.rect_stroke(r2, CornerRadius::same(0), s, egui::StrokeKind::Middle);
        }
    }
}

fn top_icon_button(ui: &mut egui::Ui, icon: TopIcon, label: &str) -> egui::Response {
    let p = pal();
    let font = FontId::proportional(12.5);
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), p.text)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(27.0 + text_w + 10.0, 26.0), Sense::click());
    let pn = ui.painter_at(rect);
    if resp.is_pointer_button_down_on() {
        pn.rect_filled(rect, CornerRadius::same(5), with_alpha(p.accent, 42));
    } else if resp.hovered() {
        pn.rect_filled(rect, CornerRadius::same(5), p.widget_hover_bg);
    }
    let fg = if resp.hovered() { p.accent } else { p.text };
    paint_top_icon(&pn, egui::pos2(rect.left() + 17.0, rect.center().y), icon, fg);
    pn.text(
        egui::pos2(rect.left() + 27.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        fg,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn ghost_btn(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ghost_btn_colored(ui, label, pal().text)
}

fn ghost_btn_colored(ui: &mut egui::Ui, label: &str, color: Color32) -> egui::Response {
    let p = pal();
    // 不能用 ui.scope：会破坏外层 horizontal_wrapped 的换行判定，按钮永远不换行
    let saved = ui.visuals().clone();
    {
        let acc = with_alpha(p.accent, 40);
        let v = ui.visuals_mut();
        v.widgets.hovered.bg_stroke = Stroke::NONE;
        v.widgets.active.bg_stroke = Stroke::NONE;
        v.widgets.hovered.weak_bg_fill = p.widget_hover_bg;
        v.widgets.hovered.bg_fill = p.widget_hover_bg;
        v.widgets.active.weak_bg_fill = acc;
        v.widgets.active.bg_fill = acc;
    }
    let resp = ui.add(
        egui::Button::new(RichText::new(label).size(12.5).color(color))
            .frame_when_inactive(false)
            .wrap_mode(egui::TextWrapMode::Extend),
    );
    *ui.visuals_mut() = saved;
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn mini_btn(ui: &mut egui::Ui, label: &str, color: Color32) -> egui::Response {
    mini_btn_sized(ui, label, color, 11.5)
}

fn mini_btn_sized(
    ui: &mut egui::Ui,
    label: &str,
    color: Color32,
    font_size: f32,
) -> egui::Response {
    let font = FontId::proportional(font_size);
    let tw = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), color)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(tw + 14.0, 20.0), Sense::click());
    let p = ui.painter_at(rect);
    if resp.is_pointer_button_down_on() {
        p.rect_filled(rect, CornerRadius::same(4), with_alpha(color, 44));
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(4), with_alpha(color, 24));
    }
    p.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        color,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn flat_btn(ui: &mut egui::Ui, label: &str, primary: bool) -> egui::Response {
    let p = pal();
    let font = FontId::proportional(12.5);
    let fg0 = if primary { on_accent() } else { p.text };
    let tw = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), fg0)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(tw + 26.0, 26.0), Sense::click());
    let pn = ui.painter_at(rect);
    let (fill, stroke, fg) = if primary {
        let base = p.accent;
        let f = if resp.is_pointer_button_down_on() {
            base.lerp_to_gamma(Color32::BLACK, 0.14)
        } else if resp.hovered() {
            base.lerp_to_gamma(Color32::WHITE, 0.10)
        } else {
            base
        };
        (f, Stroke::NONE, on_accent())
    } else {
        let f = if resp.is_pointer_button_down_on() {
            p.widget_active_bg
        } else if resp.hovered() {
            p.widget_hover_bg
        } else {
            p.widget_bg
        };
        let s = Stroke::new(
            1.0,
            if resp.hovered() {
                p.widget_hover_stroke
            } else {
                p.input_border
            },
        );
        let t = if resp.hovered() { p.accent } else { p.text };
        (f, s, t)
    };
    pn.rect(
        rect,
        CornerRadius::same(5),
        fill,
        stroke,
        egui::StrokeKind::Inside,
    );
    pn.text(rect.center(), egui::Align2::CENTER_CENTER, label, font, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn flat_toggle(ui: &mut egui::Ui, label: &str, on: bool) -> egui::Response {
    let p = pal();
    let font = FontId::proportional(12.5);
    let fg0 = if on { p.accent } else { p.text };
    let tw = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), fg0)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(tw + 22.0, 24.0), Sense::click());
    let pn = ui.painter_at(rect);
    let (fill, stroke, txt) = if on {
        (
            with_alpha(p.accent, 34),
            Stroke::new(1.0, with_alpha(p.accent, 150)),
            p.accent,
        )
    } else if resp.hovered() {
        (
            p.widget_hover_bg,
            Stroke::new(1.0, p.input_border),
            p.text,
        )
    } else {
        (
            Color32::TRANSPARENT,
            Stroke::new(1.0, with_alpha(p.border, 130)),
            p.dim,
        )
    };
    pn.rect(rect, CornerRadius::same(5), fill, stroke, egui::StrokeKind::Inside);
    pn.text(rect.center(), egui::Align2::CENTER_CENTER, label, font, txt);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn paint_layout_preview(pn: &egui::Painter, rect: egui::Rect, layout: WinLayout, hot: bool) {
    let p = pal();
    let a = rect.shrink(4.0);
    let (x, y, w, h) = (a.left(), a.top(), a.width(), a.height());
    let g = 2.5f32;
    let pane = |r: egui::Rect, main: bool| {
        let (fill, stroke) = if main {
            (
                with_alpha(p.accent, if hot { 84 } else { 58 }),
                Stroke::new(
                    1.0,
                    if hot {
                        p.accent
                    } else {
                        with_alpha(p.accent, 200)
                    },
                ),
            )
        } else {
            (p.widget_bg, Stroke::new(1.0, with_alpha(p.dim, 110)))
        };
        pn.rect(r, CornerRadius::same(2), fill, stroke, egui::StrokeKind::Inside);
    };
    let r = |px: f32, py: f32, pw: f32, ph: f32| {
        egui::Rect::from_min_size(egui::pos2(px, py), egui::vec2(pw, ph))
    };
    match layout {
        WinLayout::SideBySide => {
            let cw = (w - g) / 2.0;
            pane(r(x, y, cw, h), true);
            pane(r(x + cw + g, y, cw, h), false);
        }
        WinLayout::Stacked => {
            let ch = (h - g) / 2.0;
            pane(r(x, y, w, ch), true);
            pane(r(x, y + ch + g, w, ch), false);
        }
        WinLayout::MainLeft => {
            let lw = (w - g) * 0.6;
            let rw = w - g - lw;
            let ch = (h - g) / 2.0;
            pane(r(x, y, lw, h), true);
            pane(r(x + lw + g, y, rw, ch), false);
            pane(r(x + lw + g, y + ch + g, rw, ch), false);
        }
        WinLayout::MainTop => {
            let th = (h - g) * 0.58;
            let bh = h - g - th;
            let cw = (w - g) / 2.0;
            pane(r(x, y, w, th), true);
            pane(r(x, y + th + g, cw, bh), false);
            pane(r(x + cw + g, y + th + g, cw, bh), false);
        }
        WinLayout::Grid => {
            let cw = (w - g) / 2.0;
            let ch = (h - g) / 2.0;
            pane(r(x, y, cw, ch), true);
            pane(r(x + cw + g, y, cw, ch), false);
            pane(r(x, y + ch + g, cw, ch), false);
            pane(r(x + cw + g, y + ch + g, cw, ch), false);
        }
        WinLayout::Single => {
            pane(r(x, y, w, h), true);
        }
        WinLayout::Cascade => {
            let cw = w * 0.64;
            let ch = h * 0.62;
            let dx = (w - cw) / 2.0;
            let dy = (h - ch) / 2.0;
            pane(r(x, y, cw, ch), false);
            pane(r(x + dx * 0.55, y + dy * 0.55, cw, ch), false);
            pane(r(x + dx * 1.1, y + dy * 1.1, cw, ch), true);
        }
    }
}

fn layout_card(ui: &mut egui::Ui, layout: WinLayout) -> egui::Response {
    let p = pal();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(108.0, 64.0), Sense::click());
    let pn = ui.painter_at(rect);
    let hot = resp.hovered();
    if resp.is_pointer_button_down_on() {
        pn.rect_filled(rect, CornerRadius::same(6), p.widget_active_bg);
    } else if hot {
        pn.rect(
            rect,
            CornerRadius::same(6),
            p.widget_hover_bg,
            Stroke::new(1.0, with_alpha(p.accent, 140)),
            egui::StrokeKind::Inside,
        );
    }
    let prev = egui::Rect::from_min_size(
        egui::pos2(rect.center().x - 42.0, rect.top() + 7.0),
        egui::vec2(84.0, 38.0),
    );
    pn.rect(
        prev,
        CornerRadius::same(3),
        p.input_bg,
        Stroke::new(
            1.0,
            if hot {
                with_alpha(p.accent, 160)
            } else {
                p.border
            },
        ),
        egui::StrokeKind::Inside,
    );
    paint_layout_preview(&pn, prev, layout, hot);
    pn.text(
        egui::pos2(rect.center().x, rect.bottom() - 11.0),
        egui::Align2::CENTER_CENTER,
        layout.label(),
        FontId::proportional(11.5),
        if hot { p.accent } else { p.text },
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn layout_pill_button(
    ui: &mut egui::Ui,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    ui.scope(|ui| {
        let p = pal();
        let v = ui.visuals_mut();
        v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, with_alpha(p.border, 130));
        v.widgets.inactive.corner_radius = CornerRadius::same(12);
        v.widgets.hovered.weak_bg_fill = p.widget_hover_bg;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.input_border);
        v.widgets.hovered.corner_radius = CornerRadius::same(12);
        v.widgets.active.weak_bg_fill = p.widget_active_bg;
        v.widgets.active.bg_stroke = Stroke::new(1.0, p.input_border);
        v.widgets.active.corner_radius = CornerRadius::same(12);
        v.widgets.open.weak_bg_fill = with_alpha(p.accent, 26);
        v.widgets.open.bg_stroke = Stroke::new(1.0, with_alpha(p.accent, 115));
        v.widgets.open.corner_radius = CornerRadius::same(12);
        let btn = egui::Button::new(RichText::new("布局").size(12.5).color(p.dim))
            .min_size(egui::vec2(58.0, 24.0));
        let (resp, _) = egui::containers::menu::MenuButton::from_button(btn).ui(ui, add_contents);
        resp
    })
    .inner
}

fn win_chip(ui: &mut egui::Ui, label: &str, on: bool) -> egui::Response {
    let p = pal();
    let font = FontId::proportional(12.5);
    let fg0 = if on { p.accent } else { p.dim };
    let tw = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), fg0)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(tw + 30.0, 24.0), Sense::click());
    let pn = ui.painter_at(rect);
    let (fill, stroke) = if on {
        (
            with_alpha(p.accent, 26),
            Stroke::new(1.0, with_alpha(p.accent, 115)),
        )
    } else if resp.hovered() {
        (p.widget_hover_bg, Stroke::new(1.0, p.input_border))
    } else {
        (
            Color32::TRANSPARENT,
            Stroke::new(1.0, with_alpha(p.border, 130)),
        )
    };
    pn.rect(rect, CornerRadius::same(12), fill, stroke, egui::StrokeKind::Inside);
    let dot = egui::pos2(rect.left() + 12.0, rect.center().y);
    if on {
        pn.circle_filled(dot, 3.0, p.accent);
    } else {
        pn.circle_stroke(dot, 2.4, Stroke::new(1.0, p.hint));
    }
    let tcolor = if on {
        p.accent
    } else if resp.hovered() {
        p.text
    } else {
        p.dim
    };
    pn.text(
        egui::pos2(rect.left() + 21.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        tcolor,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn desktop_tab(
    ui: &mut egui::Ui,
    name: &str,
    active: bool,
    detached: bool,
    id: egui::Id,
) -> egui::Response {
    let p = pal();
    let font = FontId::proportional(12.5);
    let fg0 = if active { p.accent } else { p.dim };
    let tw = ui
        .painter()
        .layout_no_wrap(name.to_owned(), font.clone(), fg0)
        .size()
        .x;
    let extra = if detached { 13.0 } else { 0.0 };
    let w = tw + 22.0 + extra;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 26.0), Sense::hover());
    let resp = ui.interact(rect, id, Sense::click());
    let pn = ui.painter_at(rect);
    if active {
        pn.rect_filled(
            rect.shrink2(egui::vec2(0.0, 1.0)),
            CornerRadius::same(5),
            with_alpha(p.accent, 24),
        );
        pn.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(rect.left() + 8.0, rect.bottom() - 2.5),
                egui::vec2(w - 16.0, 2.0),
            ),
            CornerRadius::same(1),
            p.accent,
        );
    } else if resp.hovered() {
        pn.rect_filled(
            rect.shrink2(egui::vec2(0.0, 1.0)),
            CornerRadius::same(5),
            p.widget_hover_bg,
        );
    }
    let tcolor = if active {
        p.accent
    } else if resp.hovered() {
        p.text
    } else {
        p.dim
    };
    pn.text(
        egui::pos2(rect.left() + 11.0, rect.center().y - 0.5),
        egui::Align2::LEFT_CENTER,
        name,
        font,
        tcolor,
    );
    if detached {
        let c = egui::pos2(rect.right() - 11.0, rect.center().y - 0.5);
        let r = egui::Rect::from_center_size(c, egui::vec2(7.0, 7.0));
        pn.rect_stroke(
            r,
            CornerRadius::same(1),
            Stroke::new(1.0, if active { p.accent } else { p.dim }),
            egui::StrokeKind::Inside,
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn paint_brand(ui: &mut egui::Ui) {
    paint_brand_sized(ui, 18.0);
}

fn paint_brand_sized(ui: &mut egui::Ui, size: f32) {
    let p = pal();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let pn = ui.painter_at(rect);
    let radius = ((size * 0.22).round() as u8).max(2);
    pn.rect_filled(rect, CornerRadius::same(radius), p.accent);
    let c = rect.center();
    let s = size / 18.0;
    let x = |dx: f32| rect.left() + dx * s;
    let y = |dy: f32| c.y + dy * s;
    let pts = vec![
        egui::pos2(x(3.0), y(1.0)),
        egui::pos2(x(5.6), y(1.0)),
        egui::pos2(x(7.3), y(-4.2)),
        egui::pos2(x(9.5), y(4.2)),
        egui::pos2(x(11.3), y(-1.0)),
        egui::pos2(x(15.0), y(-1.0)),
    ];
    pn.add(egui::Shape::line(pts, Stroke::new(1.6 * s, on_accent())));
}

fn open_external_url(url: &str) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(0x0800_0000)
            .spawn()
            .map(|_| ())
    }
    #[cfg(not(windows))]
    {
        let opener = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        std::process::Command::new(opener)
            .arg(url)
            .spawn()
            .map(|_| ())
    }
}

fn top_menu(ui: &mut egui::Ui, label: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    let _ = top_menu_resp(ui, label, add_contents);
}

fn top_menu_resp(
    ui: &mut egui::Ui,
    label: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let p = pal();
    // 不能用 ui.scope：会破坏外层 horizontal_wrapped 的换行判定
    let saved = ui.visuals().clone();
    {
        let v = ui.visuals_mut();
        v.widgets.hovered.bg_stroke = Stroke::NONE;
        v.widgets.open.bg_stroke = Stroke::NONE;
        v.widgets.active.bg_stroke = Stroke::NONE;
        v.widgets.hovered.corner_radius = CornerRadius::same(5);
        v.widgets.open.corner_radius = CornerRadius::same(5);
        v.widgets.open.weak_bg_fill = p.widget_hover_bg;
        v.widgets.open.bg_fill = p.widget_hover_bg;
        v.widgets.open.fg_stroke = Stroke::new(1.0, p.text);
    }
    let btn = egui::Button::new(RichText::new(label).size(12.5).color(p.text))
        .frame_when_inactive(false);
    let (resp, _) = egui::containers::menu::MenuButton::from_button(btn).ui(ui, add_contents);
    *ui.visuals_mut() = saved;
    resp
}

fn segmented(ui: &mut egui::Ui, tag: &str, options: &[&str], current: &mut usize) -> bool {
    let p = pal();
    let font = FontId::proportional(12.5);
    let widths: Vec<f32> = options
        .iter()
        .map(|o| {
            ui.painter()
                .layout_no_wrap((*o).to_owned(), font.clone(), p.text)
                .size()
                .x
                + 22.0
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + 4.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(total, 24.0), Sense::hover());
    let pn = ui.painter_at(rect);
    pn.rect(
        rect,
        CornerRadius::same(6),
        p.widget_bg,
        Stroke::new(1.0, p.input_border),
        egui::StrokeKind::Inside,
    );
    let mut changed = false;
    let mut x = rect.left() + 2.0;
    for (i, (opt, w)) in options.iter().zip(widths.iter()).enumerate() {
        let r = egui::Rect::from_min_size(
            egui::pos2(x, rect.top() + 2.0),
            egui::vec2(*w, rect.height() - 4.0),
        );
        let resp = ui.interact(r, ui.scope_id().with(("seg", tag, i)), Sense::click());
        if *current == i {
            pn.rect_filled(r, CornerRadius::same(4), p.accent);
            pn.text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                *opt,
                font.clone(),
                on_accent(),
            );
        } else {
            if resp.hovered() {
                pn.rect_filled(r, CornerRadius::same(4), p.widget_hover_bg);
            }
            pn.text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                *opt,
                font.clone(),
                if resp.hovered() { p.text } else { p.dim },
            );
        }
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && *current != i {
            *current = i;
            changed = true;
        }
        x += *w;
    }
    changed
}

fn can_data_text(data: &[u8]) -> String {
    data.iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn eth_filter_value(info: &EthInfo, col: TraceCol) -> Option<String> {
    let nz = |s: &str| {
        if s.is_empty() {
            "—".to_string()
        } else {
            s.to_string()
        }
    };
    match col {
        TraceCol::SrcMac => Some(nz(&info.src_mac)),
        TraceCol::DstMac => Some(nz(&info.dst_mac)),
        TraceCol::Vlan => Some(
            info.vlan
                .map(|v| match info.vlan_pcp {
                    Some(p) if p > 0 => format!("{v} (PCP {p})"),
                    _ => format!("{v}"),
                })
                .unwrap_or_else(|| "—".to_string()),
        ),
        TraceCol::EtherType => Some(if info.ethertype != 0 {
            format!("0x{:04X} {}", info.ethertype, info.ethertype_name)
        } else {
            "—".to_string()
        }),
        TraceCol::SrcIp => Some(nz(&info.src_ip)),
        TraceCol::DstIp => Some(nz(&info.dst_ip)),
        TraceCol::Protocol => Some(nz(&info.protocol)),
        TraceCol::SrcPort => Some(
            info.src_port
                .map(|p| p.to_string())
                .unwrap_or_else(|| "—".to_string()),
        ),
        TraceCol::DstPort => Some(
            info.dst_port
                .map(|p| p.to_string())
                .unwrap_or_else(|| "—".to_string()),
        ),
        _ => None,
    }
}

fn channel_name_of(buses: &[BusConfig], frame: &Frame) -> String {
    let ch = frame.channel();
    let is_eth = matches!(frame, Frame::Eth(_));
    buses
        .iter()
        .find(|b| {
            b.channel == ch
                && match b.kind {
                    BusKind::Eth => is_eth,
                    BusKind::Can | BusKind::CanFd => !is_eth,
                }
        })
        .map(|b| b.name.clone())
        .unwrap_or_else(|| "—".to_string())
}

fn channel_search_text(buses: &[BusConfig], ch: u8) -> String {
    let mut names: Vec<&str> = buses
        .iter()
        .filter(|b| b.channel == ch)
        .map(|b| b.name.as_str())
        .collect();
    names.sort_unstable();
    names.dedup();
    if names.is_empty() {
        format!("CH{ch} (未配置总线)")
    } else {
        format!("CH{ch}  {}", names.join(" / "))
    }
}

fn frame_dir_text(frame: &Frame) -> &'static str {
    let dir_tx = match frame {
        Frame::Can(f) => f.dir_tx,
        Frame::Eth(e) => e.dir_tx,
        Frame::Error(_) => None,
    };
    match dir_tx {
        Some(true) => "Tx",
        Some(false) => "Rx",
        None => "—",
    }
}

fn frame_dir_label(frame: &Frame) -> &'static str {
    match frame_dir_text(frame) {
        "Rx" => "Rx",
        "Tx" => "Tx",
        _ => "—（无方向）",
    }
}

fn frame_kind_text(frame: &Frame) -> &'static str {
    match frame {
        Frame::Can(f) => {
            if f.fd {
                if f.brs {
                    "CAN FD BRS"
                } else {
                    "CAN FD"
                }
            } else {
                "CAN"
            }
        }
        Frame::Eth(_) => "ETH",
        Frame::Error(_) => "ERR",
    }
}

fn can_info_text(dbs: &HashMap<u8, Arc<Database>>, f: &CanFrame) -> String {
    let Some(db) = dbs.get(&f.channel) else {
        return String::new();
    };
    let Some(msg) = db.message(f.id, f.extended) else {
        return String::new();
    };
    let decoded = db.decode_signals(msg, &f.data);
    let parts: Vec<String> = decoded
        .iter()
        .take(4)
        .map(|d| {
            let val = match &d.text {
                Some(t) => t.clone(),
                None => format!("{}", d.value),
            };
            if d.unit.is_empty() {
                format!("{}={}", d.name, val)
            } else {
                format!("{}={} {}", d.name, val, d.unit)
            }
        })
        .collect();
    let mut s = parts.join("  ");
    if decoded.len() > 4 {
        s.push_str("  …");
    }
    s
}

fn frame_info_text(dbs: &HashMap<u8, Arc<Database>>, frame: &Frame) -> String {
    match frame {
        Frame::Can(f) => can_info_text(dbs, f),
        Frame::Eth(e) => log::pcap::parse_eth(&e.bytes).summary,
        Frame::Error(_) => String::new(),
    }
}

fn cands_from_map(map: HashMap<String, usize>, numeric: bool) -> Vec<ColCand> {
    let mut v: Vec<ColCand> = map
        .into_iter()
        .map(|(k, c)| ColCand {
            value: k.clone(),
            label: k,
            count: c,
        })
        .collect();
    if numeric {
        v.sort_by_key(|c| c.value.parse::<usize>().unwrap_or(0));
    } else {
        v.sort_by(|a, b| a.value.cmp(&b.value));
    }
    v
}

#[derive(Clone, Copy, PartialEq)]
enum ValueQueryMode {
    Text,
    HexTokens,
    HexConcat,
    NumberRange,
}

fn value_filter_checklist(
    ui: &mut egui::Ui,
    id: &str,
    candidates: &[ColCand],
    query: &str,
    sel: &mut HashSet<String>,
    mode: ValueQueryMode,
) -> bool {
    let range = if mode == ValueQueryMode::NumberRange {
        parse_num_range(query, false)
    } else {
        None
    };
    let tokens: Vec<String> = if mode == ValueQueryMode::HexConcat {
        query
            .split(|c: char| c == ',' || c == ';')
            .map(|t| {
                t.chars()
                    .filter(|c| c.is_ascii_hexdigit())
                    .collect::<String>()
            })
            .filter(|t| !t.is_empty())
            .map(|t| t.to_ascii_lowercase())
            .collect()
    } else {
        query
            .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
            .filter_map(|t| {
                let t = t.trim();
                let t = if mode == ValueQueryMode::HexTokens {
                    let t = t.trim_start_matches("0x").trim_start_matches("0X");
                    t.chars()
                        .filter(|c| c.is_ascii_hexdigit())
                        .collect::<String>()
                } else {
                    t.to_string()
                };
                if t.is_empty() {
                    None
                } else {
                    Some(t.to_ascii_lowercase())
                }
            })
            .collect()
    };
    let is_hex = matches!(mode, ValueQueryMode::HexTokens | ValueQueryMode::HexConcat);
    let matches = |item: &ColCand| -> bool {
        if let Some(r) = range {
            return item
                .value
                .parse::<f64>()
                .map(|v| r.matches(v))
                .unwrap_or(false);
        }
        if tokens.is_empty() {
            return true;
        }
        if is_hex {
            let clean: String = item
                .label
                .chars()
                .filter(|c| c.is_ascii_hexdigit())
                .collect();
            tokens
                .iter()
                .any(|t| contains_ignore_case(&clean, t))
        } else {
            tokens
                .iter()
                .any(|t| contains_ignore_case(&item.label, t))
        }
    };
    let matched: Vec<&ColCand> = candidates.iter().filter(|c| matches(c)).collect();
    ui.label(
        RichText::new(format!(
            "勾选筛选值（{} / {} 个；不勾选时按上方输入过滤）",
            matched.len(),
            candidates.len()
        ))
        .color(weak())
        .size(11.0),
    );
    if candidates.len() >= 500 {
        ui.label(
            RichText::new("候选值较多，仅列出前 500 个，可继续输入缩小范围")
                .color(warn())
                .size(11.0),
        );
    }
    let mut changed = false;
    egui::ScrollArea::vertical()
        .id_salt(("col_value_list", id))
        .max_height(190.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            if matched.is_empty() {
                ui.label(RichText::new("无匹配项").color(weak()).size(11.0));
            }
            for item in matched {
                let mut checked = sel.contains(&item.value);
                let short: String = if item.label.chars().count() > 44 {
                    format!("{}…", item.label.chars().take(44).collect::<String>())
                } else {
                    item.label.clone()
                };
                let text = if item.label.is_empty() {
                    format!("(空)  ({} 帧)", item.count)
                } else {
                    format!("{}  ({} 帧)", short, item.count)
                };
                let resp = ui.checkbox(&mut checked, text);
                let toggled = resp.changed();
                if !item.label.is_empty() {
                    resp.on_hover_text(&item.label);
                }
                if toggled {
                    if checked {
                        sel.insert(item.value.clone());
                    } else {
                        sel.remove(&item.value);
                    }
                    changed = true;
                }
            }
        });
    changed
}

fn frame_data_hex(frame: &Frame) -> String {
    match frame {
        Frame::Can(f) => f
            .data
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" "),
        Frame::Eth(e) => e
            .bytes
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" "),
        Frame::Error(e) => e.text.clone(),
    }
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn frame_haystack(frame: &Frame, dbs: &HashMap<u8, Arc<Database>>) -> String {
    use std::fmt::Write as _;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::new();
    match frame {
        Frame::Can(f) => {
            let _ = write!(s, "{:x} {:08x} ", f.id, f.id);
            if let Some(db) = dbs.get(&f.channel) {
                if let Some(msg) = db.message(f.id, f.extended) {
                    s.push_str(&msg.name.to_ascii_lowercase());
                    s.push(' ');
                }
            }
            for b in &f.data {
                s.push(HEX[(b >> 4) as usize] as char);
                s.push(HEX[(b & 0x0F) as usize] as char);
            }
        }
        Frame::Eth(e) => {
            let info = log::pcap::parse_eth(&e.bytes);
            s.push_str(&info.summary.to_ascii_lowercase());
            s.push(' ');
            s.push_str(&info.src_mac.to_ascii_lowercase());
            s.push(' ');
            s.push_str(&info.dst_mac.to_ascii_lowercase());
            s.push(' ');
            s.push_str(&info.protocol.to_ascii_lowercase());
            s.push(' ');
            s.push_str(&info.app_name.to_ascii_lowercase());
            s.push(' ');
            let _ = write!(s, "0x{:04x} ", info.ethertype);
            if let Some(v) = info.vlan {
                let _ = write!(s, "vlan {v} ");
            }
            // 只把前 64 字节转成 hex，避免大包全文 hex 拖慢搜索。
            for b in e.bytes.iter().take(64) {
                s.push(HEX[(b >> 4) as usize] as char);
                s.push(HEX[(b & 0x0F) as usize] as char);
            }
        }
        Frame::Error(e) => s.push_str(&e.text.to_ascii_lowercase()),
    }
    s
}

fn contains_ignore_case(hay: &str, needle_lower: &str) -> bool {
    if needle_lower.is_empty() {
        return true;
    }
    let hb = hay.as_bytes();
    let nb = needle_lower.as_bytes();
    if nb.len() > hb.len() {
        return false;
    }
    hb.windows(nb.len()).any(|w| w.eq_ignore_ascii_case(nb))
}

fn hex_contains(bytes: &[u8], pat: &str) -> bool {
    fn nib(c: u8) -> u8 {
        match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            _ => 0xFF,
        }
    }
    let pb = pat.as_bytes();
    if pb.is_empty() {
        return true;
    }
    if pb.iter().any(|&c| nib(c) == 0xFF) {
        return false;
    }
    if pb.len() % 2 == 0 {
        let hi = nib(pb[0]);
        let lo = nib(pb[1]);
        'outer: for i in 0..bytes.len() {
            if bytes[i] >> 4 != hi || bytes[i] & 0x0F != lo {
                continue;
            }
            let mut pi = 2usize;
            let mut bi = i + 1;
            while pi < pb.len() {
                if bi >= bytes.len() {
                    continue 'outer;
                }
                if bytes[bi] >> 4 != nib(pb[pi]) || bytes[bi] & 0x0F != nib(pb[pi + 1]) {
                    continue 'outer;
                }
                pi += 2;
                bi += 1;
            }
            return true;
        }
        false
    } else {
        let pat_nib: Vec<u8> = pb.iter().map(|&c| nib(c)).collect();
        let total = bytes.len() * 2;
        if pat_nib.len() > total {
            return false;
        }
        for start in 0..=(total - pat_nib.len()) {
            let mut ok = true;
            for (j, &pn) in pat_nib.iter().enumerate() {
                let pos = start + j;
                let b = bytes[pos / 2];
                let n = if pos % 2 == 0 { b >> 4 } else { b & 0x0F };
                if n != pn {
                    ok = false;
                    break;
                }
            }
            if ok {
                return true;
            }
        }
        false
    }
}

fn setup_theme(ctx: &egui::Context, theme: UiTheme) {
    let light = theme == UiTheme::Light;
    let p = if light { &LIGHT_PALETTE } else { &DARK_PALETTE };
    let mut visuals = if light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.panel_fill = p.panel_bg;
    visuals.window_fill = p.panel_bg;
    visuals.extreme_bg_color = p.input_bg;
    visuals.faint_bg_color = p.faint_bg;
    visuals.override_text_color = Some(if light {
        p.text
    } else {
        Color32::from_rgb(222, 226, 234)
    });
    visuals.window_stroke = Stroke::new(1.0, p.window_border);
    visuals.window_corner_radius = CornerRadius::same(8);
    visuals.selection.bg_fill = p.selection_bg;
    visuals.selection.stroke = Stroke::new(1.0, p.selection_text);
    visuals.hyperlink_color = p.accent;
    {
        let w = &mut visuals.widgets;
        w.inactive.weak_bg_fill = p.widget_bg;
        w.inactive.bg_fill = p.widget_bg;
        w.inactive.bg_stroke = Stroke::new(1.0, p.input_border);
        w.inactive.corner_radius = CornerRadius::same(5);
        w.hovered.weak_bg_fill = p.widget_hover_bg;
        w.hovered.bg_fill = p.widget_hover_bg;
        w.hovered.bg_stroke = Stroke::new(1.0, p.widget_hover_stroke);
        w.hovered.corner_radius = CornerRadius::same(5);
        w.active.weak_bg_fill = p.widget_active_bg;
        w.active.bg_fill = p.widget_active_bg;
        w.active.bg_stroke = Stroke::new(1.0, p.accent);
        w.active.corner_radius = CornerRadius::same(5);
        w.open.weak_bg_fill = p.widget_open_bg;
        w.open.bg_fill = p.widget_open_bg;
        w.open.bg_stroke = Stroke::new(1.0, p.input_border);
        w.noninteractive.bg_fill = p.panel_bg;
        w.noninteractive.weak_bg_fill = p.panel_bg;
        w.noninteractive.bg_stroke = Stroke::new(1.0, p.noninteractive_stroke);
        w.noninteractive.corner_radius = CornerRadius::same(4);
    }
    let egui_theme = if light {
        egui::Theme::Light
    } else {
        egui::Theme::Dark
    };
    let mut style = (*ctx.style_of(egui_theme)).clone();
    style.visuals = visuals.clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 4.0);
    style.spacing.interact_size.y = 24.0;
    style.spacing.window_margin = Margin::same(10);
    style
        .text_styles
        .insert(egui::TextStyle::Heading, FontId::proportional(14.0));
    ctx.set_theme(if light {
        egui::ThemePreference::Light
    } else {
        egui::ThemePreference::Dark
    });
    ctx.set_style_of(egui_theme, style);
    ctx.set_visuals_of(egui_theme, visuals);
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, path) in [
        ("consolas", "C:/Windows/Fonts/consola.ttf"),
        ("lucon", "C:/Windows/Fonts/lucon.ttf"),
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_string(), Arc::new(egui::FontData::from_owned(bytes)));
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, name.to_string());
            break;
        }
    }
    let candidates = [
        ("msyh", "C:/Windows/Fonts/msyh.ttc"),
        ("simhei", "C:/Windows/Fonts/simhei.ttf"),
        ("simsun", "C:/Windows/Fonts/simsun.ttc"),
    ];
    for (name, path) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_string(), Arc::new(egui::FontData::from_owned(bytes)));
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, name.to_string());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push(name.to_string());
            break;
        }
    }
    ctx.set_fonts(fonts);
}
