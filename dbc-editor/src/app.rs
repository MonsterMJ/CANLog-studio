use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Layout, Margin, RichText, Sense, Stroke,
};
use egui_extras::{Column, TableBuilder};

use canlog_core::busload;
use canlog_core::dbc::{
    signal_bit_positions, AttrDef, AttrVal, Database, Message, MuxType, Node, Signal, ValueTable,
};

use crate::{diff, search, validate};

const TREE_ROW_H: f32 = 24.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    fn palette(self) -> Palette {
        if self == ThemeMode::Light {
            LIGHT_PALETTE
        } else {
            DARK_PALETTE
        }
    }
}

#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    panel: Color32,
    card: Color32,
    header: Color32,
    border: Color32,
    input_bg: Color32,
    text: Color32,
    dim: Color32,
    accent: Color32,
    sel: Color32,
    hover: Color32,
    ok: Color32,
    warn: Color32,
    err: Color32,
    faint: Color32,
    window_border: Color32,
    widget_border: Color32,
    widget_hover: Color32,
    selection_bg: Color32,
    selection_text: Color32,
}

const LIGHT_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(242, 244, 248),
    panel: Color32::from_rgb(250, 251, 253),
    card: Color32::from_rgb(255, 255, 255),
    header: Color32::from_rgb(236, 240, 246),
    border: Color32::from_rgb(210, 217, 228),
    input_bg: Color32::from_rgb(255, 255, 255),
    text: Color32::from_rgb(30, 36, 46),
    dim: Color32::from_rgb(108, 119, 135),
    accent: Color32::from_rgb(40, 118, 210),
    sel: Color32::from_rgb(210, 227, 249),
    hover: Color32::from_rgb(232, 238, 247),
    ok: Color32::from_rgb(32, 145, 90),
    warn: Color32::from_rgb(190, 122, 20),
    err: Color32::from_rgb(208, 62, 62),
    faint: Color32::from_rgb(243, 246, 250),
    window_border: Color32::from_rgb(198, 206, 220),
    widget_border: Color32::from_rgb(204, 212, 224),
    widget_hover: Color32::from_rgb(228, 236, 247),
    selection_bg: Color32::from_rgb(198, 221, 250),
    selection_text: Color32::from_rgb(20, 60, 120),
};

const DARK_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(24, 26, 32),
    panel: Color32::from_rgb(33, 36, 44),
    card: Color32::from_rgb(41, 45, 56),
    header: Color32::from_rgb(39, 43, 53),
    border: Color32::from_rgb(54, 60, 74),
    input_bg: Color32::from_rgb(20, 22, 28),
    text: Color32::from_rgb(214, 219, 228),
    dim: Color32::from_rgb(146, 154, 168),
    accent: Color32::from_rgb(64, 156, 255),
    sel: Color32::from_rgb(33, 58, 94),
    hover: Color32::from_rgb(42, 46, 58),
    ok: Color32::from_rgb(120, 210, 150),
    warn: Color32::from_rgb(255, 200, 90),
    err: Color32::from_rgb(240, 100, 100),
    faint: Color32::from_rgb(38, 41, 50),
    window_border: Color32::from_rgb(64, 71, 88),
    widget_border: Color32::from_rgb(56, 62, 78),
    widget_hover: Color32::from_rgb(50, 56, 72),
    selection_bg: Color32::from_rgb(40, 82, 145),
    selection_text: Color32::from_rgb(225, 236, 255),
};

fn setup_theme(ctx: &egui::Context, mode: ThemeMode) {
    let light = mode == ThemeMode::Light;
    let p = mode.palette();
    let mut visuals = if light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.panel_fill = p.panel;
    visuals.window_fill = p.panel;
    visuals.extreme_bg_color = p.input_bg;
    visuals.faint_bg_color = p.faint;
    visuals.override_text_color = Some(p.text);
    visuals.window_stroke = Stroke::new(1.0, p.window_border);
    visuals.window_corner_radius = CornerRadius::same(8);
    visuals.selection.bg_fill = p.selection_bg;
    visuals.selection.stroke = Stroke::new(1.0, p.selection_text);
    {
        let w = &mut visuals.widgets;
        w.inactive.weak_bg_fill = p.card;
        w.inactive.bg_fill = p.card;
        w.inactive.bg_stroke = Stroke::new(1.0, p.widget_border);
        w.inactive.corner_radius = CornerRadius::same(4);
        w.hovered.weak_bg_fill = p.widget_hover;
        w.hovered.bg_fill = p.widget_hover;
        w.hovered.bg_stroke = Stroke::new(1.0, p.accent);
        w.hovered.corner_radius = CornerRadius::same(4);
        w.active.weak_bg_fill = p.sel;
        w.active.bg_fill = p.sel;
        w.active.bg_stroke = Stroke::new(1.0, p.accent);
        w.active.corner_radius = CornerRadius::same(4);
        w.open.weak_bg_fill = p.hover;
        w.open.bg_fill = p.hover;
        w.noninteractive.bg_fill = p.panel;
        w.noninteractive.weak_bg_fill = p.panel;
        w.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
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
    style.spacing.button_padding = egui::vec2(9.0, 4.0);
    style.spacing.interact_size.y = 24.0;
    style.spacing.window_margin = Margin::same(10);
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

#[derive(Clone, PartialEq, Eq, Debug)]
enum Selection {
    Network,
    Node(usize),
    Message(usize),
    Signal(usize, usize),
    Attribute(usize),
    ValueTable(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Section {
    Nodes,
    Attrs,
    Tables,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TreeRow {
    Root,
    Section(Section),
    Node(usize),
    NodeGroup { node: usize, rx: bool },
    OrphanHeader,
    Message(usize),
    Signal(usize, usize),
    Attribute(usize),
    Table(usize),
    Placeholder,
}

#[derive(Clone, Debug)]
enum Action {
    NewFile,
    OpenFile,
    Save,
    SaveAs,
    Quit,
    AddNode,
    AddMessage,
    AddAttrDef,
    AddValueTable,
    DeleteNode(usize),
    DeleteMessage(usize),
    DeleteSignal(usize, usize),
    DeleteAttrDef(usize),
    DeleteValueTable(usize),
    ToggleTheme,
    ShowValidate,
    ShowDiff,
    ShowHelp,
    ShowShortcuts,
}

#[derive(Clone, Debug)]
struct NewSignalForm {
    message: usize,
    name: String,
    start_bit: u32,
    length: u32,
    little_endian: bool,
    signed: bool,
    factor: f64,
    offset: f64,
    min: f64,
    max: f64,
    unit: String,
    mux_kind: u8,
    mux_value: u64,
    receivers: String,
    error: String,
}

impl NewSignalForm {
    fn for_message(msg: &Message, mi: usize) -> Self {
        let length = 8u32.min(64);
        let start_bit = next_free_bit(msg, length);
        let max = if length >= 63 {
            1_000_000_000.0
        } else {
            ((1u64 << length) - 1) as f64
        };
        Self {
            message: mi,
            name: unique_signal_name(msg, "New_Signal"),
            start_bit,
            length,
            little_endian: true,
            signed: false,
            factor: 1.0,
            offset: 0.0,
            min: 0.0,
            max,
            unit: String::new(),
            mux_kind: 0,
            mux_value: 0,
            receivers: String::new(),
            error: String::new(),
        }
    }
}

fn next_free_bit(msg: &Message, length: u32) -> u32 {
    let total_bits = (msg.dlc.max(1) as u32) * 8;
    let mut occupied = HashSet::new();
    for s in &msg.signals {
        for p in signal_bit_positions(s) {
            occupied.insert(p);
        }
    }
    for start in 0..total_bits.max(64) {
        if (start + length <= total_bits.max(8))
            && (0..length).all(|i| !occupied.contains(&(start + i)))
        {
            return start;
        }
    }
    0
}

fn unique_signal_name(msg: &Message, base: &str) -> String {
    if !msg.signals.iter().any(|s| s.name == base) {
        return base.to_string();
    }
    let mut i = 1;
    loop {
        let cand = format!("{base}_{i}");
        if !msg.signals.iter().any(|s| s.name == cand) {
            return cand;
        }
        i += 1;
    }
}

fn unique_node_name(db: &Database) -> String {
    let mut base = "New_Node".to_string();
    let mut i = 1;
    while db.nodes.iter().any(|n| n.name == base) {
        base = format!("New_Node_{i}");
        i += 1;
    }
    base
}

fn unique_message_name(db: &Database) -> String {
    let mut base = "New_Message".to_string();
    let mut i = 1;
    while db.messages.iter().any(|m| m.name == base) {
        base = format!("New_Message_{i}");
        i += 1;
    }
    base
}

fn unique_attr_name(db: &Database) -> String {
    let mut base = "New_Attribute".to_string();
    let mut i = 1;
    while db.attr_defs.iter().any(|d| d.name == base) {
        base = format!("New_Attribute_{i}");
        i += 1;
    }
    base
}

fn unique_vt_name(db: &Database) -> String {
    let mut base = "New_ValueTable".to_string();
    let mut i = 1;
    while db.value_tables.iter().any(|v| v.name == base) {
        base = format!("New_ValueTable_{i}");
        i += 1;
    }
    base
}

fn unique_vt_entry(vt: &ValueTable) -> i64 {
    vt.entries.iter().map(|(k, _)| *k).max().map(|m| m + 1).unwrap_or(0)
}

fn kind_color(kind: search::Kind) -> Color32 {
    match kind {
        search::Kind::Message => Color32::from_rgb(56, 132, 224),
        search::Kind::Signal => Color32::from_rgb(46, 160, 118),
        search::Kind::Node => Color32::from_rgb(226, 138, 42),
        search::Kind::Attribute => Color32::from_rgb(150, 106, 228),
    }
}

fn sig_color(idx: usize) -> Color32 {
    const COLORS: [Color32; 8] = [
        Color32::from_rgb(66, 133, 244),
        Color32::from_rgb(52, 168, 120),
        Color32::from_rgb(244, 160, 54),
        Color32::from_rgb(156, 102, 232),
        Color32::from_rgb(228, 90, 120),
        Color32::from_rgb(46, 168, 190),
        Color32::from_rgb(190, 168, 58),
        Color32::from_rgb(140, 142, 154),
    ];
    COLORS[idx % COLORS.len()]
}

fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

struct Options {
    path: Option<PathBuf>,
    theme: ThemeMode,
    palette_query: Option<String>,
    select: Option<String>,
    validate: bool,
    diff: Option<PathBuf>,
    open_diff_dialog: bool,
    busload_dialog: bool,
    busload_rates: Option<String>,
    shot: Option<PathBuf>,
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

fn kbit_text(bps: u32) -> String {
    let k = bps as f64 / 1000.0;
    if (k - k.round()).abs() < 1e-6 {
        format!("{}", k.round() as i64)
    } else {
        format!("{k}")
    }
}

struct StartupExtras {
    palette_query: Option<String>,
    select: Option<String>,
    validate: bool,
    diff: Option<PathBuf>,
    open_diff_dialog: bool,
    busload_dialog: bool,
    busload_rates: Option<String>,
}

pub fn run(cli_args: Vec<String>) -> Result<(), String> {
    let mut opts = Options {
        path: None,
        theme: ThemeMode::Light,
        palette_query: None,
        select: None,
        validate: false,
        diff: None,
        open_diff_dialog: false,
        busload_dialog: false,
        busload_rates: None,
        shot: None,
    };
    for a in cli_args {
        if let Some(v) = a.strip_prefix("--theme=") {
            opts.theme = if v.eq_ignore_ascii_case("dark") {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
        } else if let Some(v) = a.strip_prefix("--palette=") {
            opts.palette_query = Some(v.to_string());
        } else if let Some(v) = a.strip_prefix("--select=") {
            opts.select = Some(v.to_string());
        } else if a == "--validate" {
            opts.validate = true;
        } else if let Some(v) = a.strip_prefix("--diff=") {
            opts.diff = Some(PathBuf::from(v));
        } else if a == "--open-diff" {
            opts.open_diff_dialog = true;
        } else if a == "--busload-dialog" {
            opts.busload_dialog = true;
        } else if let Some(v) = a.strip_prefix("--busload-rates=") {
            opts.busload_rates = Some(v.to_string());
        } else if let Some(v) = a.strip_prefix("--shot=") {
            opts.shot = Some(PathBuf::from(v));
        } else if !a.starts_with("--") {
            opts.path = Some(PathBuf::from(a));
        }
    }
    let startup_theme = opts.theme;
    let eframe_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1040.0, 640.0])
            .with_title("DBC_Editor - DBC 编辑器"),
        ..Default::default()
    };
    let extras = StartupExtras {
        palette_query: opts.palette_query,
        select: opts.select,
        validate: opts.validate,
        diff: opts.diff,
        open_diff_dialog: opts.open_diff_dialog,
        busload_dialog: opts.busload_dialog,
        busload_rates: opts.busload_rates,
    };
    let path = opts.path;
    let shot = opts.shot;
    eframe::run_native(
        "DBC_Editor",
        eframe_options,
        Box::new(move |cc| {
            let mut app = EditorApp::new(cc, startup_theme);
            app.shot_path = shot;
            if let Some(p) = path {
                app.load_path(p);
            }
            app.apply_startup(extras);
            Ok(Box::new(app))
        }),
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

struct EditorApp {
    db: Database,
    dirty: bool,
    theme: ThemeMode,
    selection: Selection,
    items: Vec<search::Item>,
    items_dirty: bool,
    palette_open: bool,
    palette_guard: bool,
    palette_query: String,
    palette_results: Vec<usize>,
    palette_sel: usize,
    palette_focus: bool,
    palette_ms: f32,
    expanded: HashSet<usize>,
    node_open: HashSet<usize>,
    node_tx_open: HashSet<usize>,
    node_rx_open: HashSet<usize>,
    orphan_open: bool,
    open_nodes: bool,
    open_attrs: bool,
    open_tables: bool,
    msg_tab: u8,
    pending_scroll_row: Option<usize>,
    id_buf: String,
    id_buf_for: Option<(usize, u32)>,
    id_buf_err: bool,
    attr_add_choice: HashMap<String, String>,
    new_signal: Option<NewSignalForm>,
    validate_open: bool,
    issues: Vec<validate::Issue>,
    issues_dirty: bool,
    diff_open: bool,
    diff_path: String,
    diff_entries: Vec<diff::Entry>,
    diff_error: String,
    diff_loaded: bool,
    diff_show_added: bool,
    diff_show_removed: bool,
    diff_show_modified: bool,
    help_open: bool,
    confirm_action: Option<Action>,
    busload_open: bool,
    busload_nom_text: String,
    busload_data_text: String,
    busload_err: String,
    busload_nom: Option<u32>,
    busload_data: Option<u32>,
    busload_focus: bool,
    status: String,
    status_err: bool,
    last_title: String,
    quit_requested: bool,
    theme_resend_frames: u8,
    theme_resend_t: f64,
    shot_path: Option<PathBuf>,
    shot_frames: u32,
    shot_done: Arc<AtomicBool>,
}

impl EditorApp {
    fn new(cc: &eframe::CreationContext, theme: ThemeMode) -> Self {
        setup_fonts(&cc.egui_ctx);
        setup_theme(&cc.egui_ctx, theme);
        Self {
            db: Database::empty(),
            dirty: false,
            theme,
            selection: Selection::Network,
            items: Vec::new(),
            items_dirty: true,
            palette_open: false,
            palette_guard: false,
            palette_query: String::new(),
            palette_results: Vec::new(),
            palette_sel: 0,
            palette_focus: false,
            palette_ms: 0.0,
            expanded: HashSet::new(),
            node_open: HashSet::new(),
            node_tx_open: HashSet::new(),
            node_rx_open: HashSet::new(),
            orphan_open: false,
            open_nodes: true,
            open_attrs: true,
            open_tables: true,
            msg_tab: 0,
            pending_scroll_row: None,
            id_buf: String::new(),
            id_buf_for: None,
            id_buf_err: false,
            attr_add_choice: HashMap::new(),
            new_signal: None,
            validate_open: false,
            issues: Vec::new(),
            issues_dirty: true,
            diff_open: false,
            diff_path: String::new(),
            diff_entries: Vec::new(),
            diff_error: String::new(),
            diff_loaded: false,
            diff_show_added: true,
            diff_show_removed: true,
            diff_show_modified: true,
            help_open: false,
            confirm_action: None,
            busload_open: false,
            busload_nom_text: String::new(),
            busload_data_text: String::new(),
            busload_err: String::new(),
            busload_nom: None,
            busload_data: None,
            busload_focus: false,
            status: "就绪 — 打开 DBC 文件或使用 文件→新建；Ctrl+K 全局模糊搜索".into(),
            status_err: false,
            last_title: String::new(),
            quit_requested: false,
            theme_resend_frames: 0,
            theme_resend_t: -1.0,
            shot_path: None,
            shot_frames: 0,
            shot_done: Arc::new(AtomicBool::new(false)),
        }
    }

    fn apply_startup(&mut self, ex: StartupExtras) {
        if let Some(sel) = ex.select {
            self.select_by_spec(&sel);
        }
        if let Some(p) = ex.diff {
            self.run_diff(p);
            self.diff_open = true;
        }
        if ex.open_diff_dialog {
            self.diff_open = true;
        }
        if let Some(q) = ex.palette_query {
            self.open_palette_with_query(q);
        }
        if ex.validate {
            self.open_validate();
        }
        if let Some(rates) = ex.busload_rates {
            let mut parts = rates.split(',');
            let nom = parts.next().and_then(busload::parse_bitrate_input);
            let data = parts.next().and_then(busload::parse_bitrate_input);
            self.busload_nom = nom;
            self.busload_data = data;
        }
        if ex.busload_dialog {
            self.open_busload_dialog();
        }
    }

    fn open_busload_dialog(&mut self) {
        let nom = self.busload_nom.or_else(|| self.db.nominal_bitrate());
        let data = self.busload_data.or_else(|| self.db.data_bitrate());
        self.busload_nom_text = nom.map(kbit_text).unwrap_or_default();
        self.busload_data_text = data.map(kbit_text).unwrap_or_default();
        self.busload_err.clear();
        self.busload_focus = true;
        self.busload_open = true;
    }

    fn reset_busload_override(&mut self) {
        self.busload_open = false;
        self.busload_err.clear();
        self.busload_nom = None;
        self.busload_data = None;
        self.busload_focus = false;
    }

    fn select_by_spec(&mut self, spec: &str) {
        let (msg_name, sig_name) = match spec.split_once('.') {
            Some((m, s)) => (m, Some(s)),
            None => (spec, None),
        };
        if msg_name.eq_ignore_ascii_case("network") {
            self.selection = Selection::Network;
            return;
        }
        if let Some(mi) = self.db.messages.iter().position(|m| m.name == msg_name) {
            if let Some(sn) = sig_name {
                if let Some(si) = self.db.messages[mi].signals.iter().position(|s| s.name == sn) {
                    self.focus_selection(Selection::Signal(mi, si));
                    return;
                }
            }
            self.focus_selection(Selection::Message(mi));
            return;
        }
        if let Some(ni) = self.db.nodes.iter().position(|n| n.name == spec) {
            self.focus_selection(Selection::Node(ni));
            return;
        }
        if let Some(ai) = self.db.attr_defs.iter().position(|d| d.name == spec) {
            self.focus_selection(Selection::Attribute(ai));
            return;
        }
        if let Some(ti) = self.db.value_tables.iter().position(|v| v.name == spec) {
            self.focus_selection(Selection::ValueTable(ti));
        }
    }

    fn palette(&self) -> Palette {
        self.theme.palette()
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.items_dirty = true;
        self.issues_dirty = true;
    }

    fn ensure_items(&mut self) {
        if self.items_dirty {
            self.items = search::build_items(&self.db);
            self.items_dirty = false;
        }
    }

    fn rebuild_items_now(&mut self) {
        self.items = search::build_items(&self.db);
        self.items_dirty = false;
    }

    fn has_file(&self) -> bool {
        !self.db.path.as_os_str().is_empty()
    }

    fn load_path(&mut self, path: PathBuf) -> bool {
        match Database::load(&path) {
            Ok(db) => {
                let count = db.messages.len();
                let sigs: usize = db.messages.iter().map(|m| m.signals.len()).sum();
                self.db = db;
                self.dirty = false;
                self.selection = Selection::Network;
                self.expanded.clear();
                self.node_open.clear();
                self.node_tx_open.clear();
                self.node_rx_open.clear();
                self.orphan_open = false;
                self.msg_tab = 0;
                self.id_buf_for = None;
                self.id_buf_err = false;
                self.attr_add_choice.clear();
                self.new_signal = None;
                self.issues_dirty = true;
                self.issues.clear();
                self.diff_entries.clear();
                self.diff_loaded = false;
                self.diff_error.clear();
                self.palette_open = false;
                self.palette_results.clear();
                self.reset_busload_override();
                self.rebuild_items_now();
                self.status = format!(
                    "已打开 {} — 报文 {} · 信号 {}",
                    self.db.path.display(),
                    count,
                    sigs
                );
                self.status_err = false;
                true
            }
            Err(e) => {
                self.status = format!("打开失败: {e}");
                self.status_err = true;
                false
            }
        }
    }

    fn open_file_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("DBC 文件", &["dbc"])
            .pick_file()
        {
            self.load_path(p);
        }
    }

    fn save(&mut self, save_as: bool) -> bool {
        let mut path = if save_as || !self.has_file() {
            let name = if self.has_file() {
                self.db
                    .path
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "untitled.dbc".into())
            } else {
                "untitled.dbc".into()
            };
            match rfd::FileDialog::new()
                .add_filter("DBC 文件", &["dbc"])
                .set_file_name(name)
                .save_file()
            {
                Some(p) => p,
                None => return false,
            }
        } else {
            self.db.path.clone()
        };
        if path.extension().is_none() {
            path.set_extension("dbc");
        }
        let text = self.db.to_dbc();
        match std::fs::write(&path, text) {
            Ok(_) => {
                self.db.path = path.clone();
                self.db.name = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "DBC".into());
                self.dirty = false;
                self.status = format!("已保存 {}", path.display());
                self.status_err = false;
                true
            }
            Err(e) => {
                self.status = format!("保存失败: {e}");
                self.status_err = true;
                false
            }
        }
    }

    fn request_action(&mut self, act: Action) {
        let discardable = matches!(act, Action::NewFile | Action::OpenFile);
        if discardable && self.dirty {
            self.confirm_action = Some(act);
        } else {
            self.handle_action(act);
        }
    }

    fn handle_action(&mut self, act: Action) {
        match act {
            Action::NewFile => {
                self.db = Database::empty();
                self.dirty = false;
                self.selection = Selection::Network;
                self.expanded.clear();
                self.node_open.clear();
                self.node_tx_open.clear();
                self.node_rx_open.clear();
                self.orphan_open = false;
                self.msg_tab = 0;
                self.id_buf_for = None;
                self.id_buf_err = false;
                self.attr_add_choice.clear();
                self.new_signal = None;
                self.issues.clear();
                self.issues_dirty = true;
                self.diff_entries.clear();
                self.diff_loaded = false;
                self.diff_error.clear();
                self.palette_open = false;
                self.reset_busload_override();
                self.rebuild_items_now();
                self.status = "新建空白 DBC".into();
                self.status_err = false;
            }
            Action::OpenFile => {
                self.open_file_dialog();
            }
            Action::Save => {
                let _ = self.save(false);
            }
            Action::SaveAs => {
                let _ = self.save(true);
            }
            Action::Quit => {
                self.quit_requested = true;
            }
            Action::AddNode => {
                let name = unique_node_name(&self.db);
                self.db.nodes.push(Node {
                    name: name.clone(),
                    ..Default::default()
                });
                self.open_nodes = true;
                self.selection = Selection::Node(self.db.nodes.len() - 1);
                self.mark_dirty();
                self.status = format!("已新增节点 {name}");
                self.status_err = false;
                self.focus_selection(self.selection.clone());
            }
            Action::AddMessage => {
                let id = (0x100u32..=0x7FE)
                    .find(|id| {
                        !self
                            .db
                            .messages
                            .iter()
                            .any(|m| m.id == *id && !m.extended)
                    })
                    .unwrap_or(0x7FF);
                let name = unique_message_name(&self.db);
                let sender = self
                    .db
                    .nodes
                    .first()
                    .map(|n| n.name.clone())
                    .unwrap_or_else(|| "Vector__XXX".into());
                self.db.messages.push(Message {
                    id,
                    extended: false,
                    name: name.clone(),
                    dlc: 8,
                    sender,
                    comment: String::new(),
                    signals: Vec::new(),
                    fd: false,
                    attrs: Vec::new(),
                });
                self.db.rebuild_index();
                let mi = self.db.messages.len() - 1;
                self.focus_selection(Selection::Message(mi));
                self.mark_dirty();
                self.status = format!("已新增报文 {name} (0x{id:X})");
                self.status_err = false;
            }
            Action::AddAttrDef => {
                let name = unique_attr_name(&self.db);
                self.db.attr_defs.push(AttrDef {
                    name: name.clone(),
                    object: String::new(),
                    value_type: "STRING".into(),
                    min: String::new(),
                    max: String::new(),
                    enum_values: Vec::new(),
                    default: String::new(),
                    default_quoted: true,
                    has_default: false,
                });
                self.open_attrs = true;
                self.selection = Selection::Attribute(self.db.attr_defs.len() - 1);
                self.mark_dirty();
                self.status = format!("已新增属性定义 {name}");
                self.status_err = false;
                self.focus_selection(self.selection.clone());
            }
            Action::AddValueTable => {
                let name = unique_vt_name(&self.db);
                self.db.value_tables.push(ValueTable {
                    name: name.clone(),
                    entries: Vec::new(),
                });
                self.open_tables = true;
                self.selection = Selection::ValueTable(self.db.value_tables.len() - 1);
                self.mark_dirty();
                self.status = format!("已新增值表 {name}");
                self.status_err = false;
                self.focus_selection(self.selection.clone());
            }
            Action::DeleteNode(ni) => {
                if ni < self.db.nodes.len() {
                    let name = self.db.nodes.remove(ni).name;
                    self.shift_node_sets(ni);
                    self.mark_dirty();
                    self.selection = Selection::Network;
                    self.status = format!("已删除节点 {name}");
                    self.status_err = false;
                    self.adjust_after_delete();
                }
            }
            Action::DeleteMessage(mi) => {
                if mi < self.db.messages.len() {
                    let name = self.db.messages.remove(mi).name;
                    self.expanded.clear();
                    self.db.rebuild_index();
                    self.selection = Selection::Network;
                    self.mark_dirty();
                    self.status = format!("已删除报文 {name}");
                    self.status_err = false;
                }
            }
            Action::DeleteSignal(mi, si) => {
                if let Some(m) = self.db.messages.get_mut(mi) {
                    if si < m.signals.len() {
                        let name = m.signals.remove(si).name;
                        let mname = m.name.clone();
                        self.selection = match &self.selection {
                            Selection::Signal(sm, ss) if *sm == mi => {
                                if *ss == si {
                                    Selection::Message(mi)
                                } else if *ss > si {
                                    Selection::Signal(mi, *ss - 1)
                                } else {
                                    Selection::Signal(mi, *ss)
                                }
                            }
                            other => other.clone(),
                        };
                        self.mark_dirty();
                        self.status = format!("已从 {mname} 删除信号 {name}");
                        self.status_err = false;
                    }
                }
            }
            Action::DeleteAttrDef(ai) => {
                if ai < self.db.attr_defs.len() {
                    let name = self.db.attr_defs.remove(ai).name;
                    self.remove_attr_values(&name);
                    self.selection = Selection::Network;
                    self.mark_dirty();
                    self.status = format!("已删除属性定义 {name} 及其取值");
                    self.status_err = false;
                }
            }
            Action::DeleteValueTable(ti) => {
                if ti < self.db.value_tables.len() {
                    let name = self.db.value_tables.remove(ti).name;
                    self.selection = Selection::Network;
                    self.mark_dirty();
                    self.status = format!("已删除值表 {name}");
                    self.status_err = false;
                }
            }
            Action::ToggleTheme => {
                self.theme = if self.theme == ThemeMode::Light {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                };
            }
            Action::ShowValidate => {
                self.open_validate();
            }
            Action::ShowDiff => {
                self.diff_open = true;
            }
            Action::ShowHelp | Action::ShowShortcuts => {
                self.help_open = true;
            }
        }
    }

    fn adjust_after_delete(&mut self) {
        match &self.selection {
            Selection::Node(i) if *i >= self.db.nodes.len() => self.selection = Selection::Network,
            Selection::Message(i) if *i >= self.db.messages.len() => {
                self.selection = Selection::Network
            }
            Selection::Signal(mi, si) => {
                if *mi >= self.db.messages.len()
                    || *si >= self.db.messages[*mi].signals.len()
                {
                    self.selection = Selection::Network;
                }
            }
            Selection::Attribute(i) if *i >= self.db.attr_defs.len() => {
                self.selection = Selection::Network
            }
            Selection::ValueTable(i) if *i >= self.db.value_tables.len() => {
                self.selection = Selection::Network
            }
            _ => {}
        }
    }

    fn remove_attr_values(&mut self, name: &str) {
        let strip = |attrs: &mut Vec<AttrVal>| attrs.retain(|a| a.name != name);
        strip(&mut self.db.network_attrs);
        for n in &mut self.db.nodes {
            strip(&mut n.attrs);
        }
        for m in &mut self.db.messages {
            strip(&mut m.attrs);
            for s in &mut m.signals {
                strip(&mut s.attrs);
            }
        }
    }

    fn open_validate(&mut self) {
        self.validate_open = true;
        self.issues = validate::validate(&self.db);
        self.issues_dirty = false;
    }

    fn run_diff(&mut self, b_path: PathBuf) {
        match Database::load(&b_path) {
            Ok(b) => {
                self.diff_entries = diff::diff(&self.db, &b);
                self.diff_error.clear();
                self.diff_loaded = true;
                self.diff_path = b_path.display().to_string();
                self.status = format!(
                    "Diff 完成: 共 {} 处差异（对比 {}）",
                    self.diff_entries.len(),
                    b_path.display()
                );
                self.status_err = false;
            }
            Err(e) => {
                self.diff_entries.clear();
                self.diff_error = e.clone();
                self.diff_loaded = false;
                self.status = format!("Diff 加载失败: {e}");
                self.status_err = true;
            }
        }
    }

    fn build_rows(&self) -> Vec<TreeRow> {
        let mut rows = Vec::new();
        rows.push(TreeRow::Root);
        rows.push(TreeRow::Section(Section::Nodes));
        if self.open_nodes {
            for ni in 0..self.db.nodes.len() {
                rows.push(TreeRow::Node(ni));
                if self.node_open.contains(&ni) {
                    let tx = node_tx_list(&self.db, ni);
                    rows.push(TreeRow::NodeGroup { node: ni, rx: false });
                    if self.node_tx_open.contains(&ni) {
                        if tx.is_empty() {
                            rows.push(TreeRow::Placeholder);
                        } else {
                            for mi in tx {
                                push_msg_rows(&mut rows, &self.db, &self.expanded, mi);
                            }
                        }
                    }
                    let rx = node_rx_list(&self.db, ni);
                    rows.push(TreeRow::NodeGroup { node: ni, rx: true });
                    if self.node_rx_open.contains(&ni) {
                        if rx.is_empty() {
                            rows.push(TreeRow::Placeholder);
                        } else {
                            for mi in rx {
                                push_msg_rows(&mut rows, &self.db, &self.expanded, mi);
                            }
                        }
                    }
                }
            }
            let orphans = orphan_msg_list(&self.db);
            if !orphans.is_empty() {
                rows.push(TreeRow::OrphanHeader);
                if self.orphan_open {
                    for mi in orphans {
                        push_msg_rows(&mut rows, &self.db, &self.expanded, mi);
                    }
                }
            }
        }
        rows.push(TreeRow::Section(Section::Attrs));
        if self.open_attrs {
            for ai in 0..self.db.attr_defs.len() {
                rows.push(TreeRow::Attribute(ai));
            }
        }
        rows.push(TreeRow::Section(Section::Tables));
        if self.open_tables {
            for ti in 0..self.db.value_tables.len() {
                rows.push(TreeRow::Table(ti));
            }
        }
        rows
    }

    fn row_matches(row: &TreeRow, sel: &Selection) -> bool {
        match (row, sel) {
            (TreeRow::Root, Selection::Network) => true,
            (TreeRow::Message(mi), Selection::Message(smi)) => mi == smi,
            (TreeRow::Signal(mi, si), Selection::Signal(smi, ssi)) => mi == smi && si == ssi,
            (TreeRow::Node(ni), Selection::Node(sni)) => ni == sni,
            (TreeRow::Attribute(ai), Selection::Attribute(sai)) => ai == sai,
            (TreeRow::Table(ti), Selection::ValueTable(sti)) => ti == sti,
            _ => false,
        }
    }

    fn expand_message_path(&mut self, mi: usize) {
        let Some(m) = self.db.messages.get(mi) else {
            return;
        };
        self.open_nodes = true;
        if let Some(ni) = self.db.nodes.iter().position(|n| n.name == m.sender) {
            self.node_open.insert(ni);
            self.node_tx_open.insert(ni);
        } else {
            self.orphan_open = true;
        }
    }

    fn focus_selection(&mut self, sel: Selection) {
        match &sel {
            Selection::Node(ni) => {
                self.open_nodes = true;
                self.node_open.insert(*ni);
            }
            Selection::Message(mi) => self.expand_message_path(*mi),
            Selection::Signal(mi, _) => {
                self.expand_message_path(*mi);
                self.expanded.insert(*mi);
            }
            Selection::Attribute(_) => self.open_attrs = true,
            Selection::ValueTable(_) => self.open_tables = true,
            Selection::Network => {}
        }
        self.selection = sel.clone();
        let rows = self.build_rows();
        if let Some(pos) = rows.iter().position(|r| Self::row_matches(r, &sel)) {
            self.pending_scroll_row = Some(pos);
        }
    }

    fn shift_node_sets(&mut self, removed: usize) {
        let shift = |set: &HashSet<usize>| -> HashSet<usize> {
            set.iter()
                .filter(|&&i| i != removed)
                .map(|&i| if i > removed { i - 1 } else { i })
                .collect()
        };
        self.node_open = shift(&self.node_open);
        self.node_tx_open = shift(&self.node_tx_open);
        self.node_rx_open = shift(&self.node_rx_open);
    }

    fn open_palette(&mut self) {
        self.palette_open = true;
        self.palette_guard = true;
        self.palette_sel = 0;
        self.palette_focus = true;
        self.palette_query.clear();
        self.ensure_items();
        self.update_palette_results();
    }

    fn open_palette_with_query(&mut self, q: String) {
        self.palette_open = true;
        self.palette_guard = true;
        self.palette_sel = 0;
        self.palette_focus = true;
        self.palette_query = q;
        self.ensure_items();
        self.update_palette_results();
    }

    fn update_palette_results(&mut self) {
        self.ensure_items();
        let (res, ms) = search::search(&self.items, &self.palette_query, 12);
        self.palette_results = res;
        self.palette_ms = ms;
        if self.palette_sel >= self.palette_results.len() {
            self.palette_sel = 0;
        }
    }

    fn jump_to_item(&mut self, item_idx: usize) {
        let Some(it) = self.items.get(item_idx).cloned() else {
            return;
        };
        self.palette_open = false;
        let sel = match it.kind {
            search::Kind::Message => match it.message {
                Some(mi) => Selection::Message(mi),
                None => return,
            },
            search::Kind::Signal => match (it.message, it.signal) {
                (Some(mi), Some(si)) => Selection::Signal(mi, si),
                _ => return,
            },
            search::Kind::Node => match it.node {
                Some(ni) => Selection::Node(ni),
                None => return,
            },
            search::Kind::Attribute => match it.attr {
                Some(ai) => Selection::Attribute(ai),
                None => return,
            },
        };
        self.focus_selection(sel);
        self.status = format!("定位: {} {}", it.kind.label(), it.name);
        self.status_err = false;
    }

    fn apply_theme(&mut self, ctx: &egui::Context, mode: ThemeMode) {
        self.theme = mode;
        setup_theme(ctx, mode);
        ctx.request_repaint();
    }

    // ---------------- UI ----------------

    fn show_top(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let title = match (&self.db.path, self.dirty) {
            (p, true) if !p.as_os_str().is_empty() => {
                format!("{} *", p.file_name().unwrap_or_default().to_string_lossy())
            }
            (p, false) if !p.as_os_str().is_empty() => {
                p.file_name().unwrap_or_default().to_string_lossy().to_string()
            }
            (_, true) => "未命名 *".into(),
            (_, false) => self.db.name.clone(),
        };
        let win_title = format!("DBC_Editor - {title}");
        if win_title != self.last_title {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Title(win_title));
            self.last_title = title.clone();
        }
        let mut act: Option<Action> = None;
        let mut pick_theme: Option<ThemeMode> = None;
        let mut open_search = false;

        egui::Panel::top("editor_menubar")
            .frame(
                egui::Frame::new()
                    .fill(pal.header)
                    .inner_margin(Margin::symmetric(10, 4)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.label(
                        RichText::new("DBC_Editor")
                            .size(15.5)
                            .strong()
                            .color(pal.accent),
                    );
                    ui.add_space(10.0);
                    ui.scope(|ui| {
                        flat_menu_style(ui, &pal);
                        ui.menu_button("文件", |ui| {
                            if ui.button("新建 DBC").clicked() {
                                ui.close();
                                act = Some(Action::NewFile);
                            }
                            if ui.button("打开…").clicked() {
                                ui.close();
                                act = Some(Action::OpenFile);
                            }
                            ui.separator();
                            if ui.button("保存").clicked() {
                                ui.close();
                                act = Some(Action::Save);
                            }
                            if ui.button("另存为…").clicked() {
                                ui.close();
                                act = Some(Action::SaveAs);
                            }
                            ui.separator();
                            if ui.button("退出").clicked() {
                                ui.close();
                                act = Some(Action::Quit);
                            }
                        });
                        ui.menu_button("编辑", |ui| {
                            if ui.button("新增报文").clicked() {
                                ui.close();
                                act = Some(Action::AddMessage);
                            }
                            if ui.button("新增节点").clicked() {
                                ui.close();
                                act = Some(Action::AddNode);
                            }
                            if ui.button("新增属性定义").clicked() {
                                ui.close();
                                act = Some(Action::AddAttrDef);
                            }
                            if ui.button("新增值表").clicked() {
                                ui.close();
                                act = Some(Action::AddValueTable);
                            }
                            ui.separator();
                            let del = match &self.selection {
                                Selection::Node(i) => Some(("删除当前节点", Action::DeleteNode(*i))),
                                Selection::Message(i) => {
                                    Some(("删除当前报文", Action::DeleteMessage(*i)))
                                }
                                Selection::Signal(mi, si) => {
                                    Some(("删除当前信号", Action::DeleteSignal(*mi, *si)))
                                }
                                Selection::Attribute(i) => {
                                    Some(("删除当前属性定义", Action::DeleteAttrDef(*i)))
                                }
                                Selection::ValueTable(i) => {
                                    Some(("删除当前值表", Action::DeleteValueTable(*i)))
                                }
                                Selection::Network => None,
                            };
                            if let Some((label, a)) = del {
                                if ui.button(label).clicked() {
                                    ui.close();
                                    act = Some(a);
                                }
                            } else {
                                ui.add_enabled(false, egui::Button::new("删除当前对象"));
                            }
                        });
                        ui.menu_button("视图", |ui| {
                            if ui
                                .selectable_label(self.theme == ThemeMode::Light, "浅色主题")
                                .clicked()
                            {
                                pick_theme = Some(ThemeMode::Light);
                                ui.close();
                            }
                            if ui
                                .selectable_label(self.theme == ThemeMode::Dark, "深色主题")
                                .clicked()
                            {
                                pick_theme = Some(ThemeMode::Dark);
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("折叠全部节点").clicked() {
                                self.node_open.clear();
                                self.node_tx_open.clear();
                                self.node_rx_open.clear();
                                self.orphan_open = false;
                                ui.close();
                            }
                            if ui.button("折叠全部报文信号").clicked() {
                                self.expanded.clear();
                                ui.close();
                            }
                        });
                        ui.menu_button("工具", |ui| {
                            if ui.button("全局搜索 (Ctrl+K)").clicked() {
                                ui.close();
                                open_search = true;
                            }
                            if ui.button("一致性校验").clicked() {
                                ui.close();
                                act = Some(Action::ShowValidate);
                            }
                            if ui.button("DBC Diff 对比…").clicked() {
                                ui.close();
                                act = Some(Action::ShowDiff);
                            }
                        });
                        ui.menu_button("帮助", |ui| {
                            if ui.button("快捷键说明").clicked() {
                                ui.close();
                                act = Some(Action::ShowHelp);
                            }
                        });
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let (rect, resp) =
                            ui.allocate_exact_size(egui::vec2(280.0, 24.0), Sense::click());
                        let p = ui.painter_at(rect);
                        let hov = resp.hovered();
                        p.rect_filled(
                            rect,
                            CornerRadius::same(6),
                            if hov { pal.card } else { pal.input_bg },
                        );
                        p.rect_stroke(
                            rect,
                            CornerRadius::same(6),
                            Stroke::new(1.0, if hov { pal.accent } else { pal.border }),
                            egui::StrokeKind::Inside,
                        );
                        let ic = egui::pos2(rect.left() + 14.0, rect.center().y - 0.5);
                        let icol = if hov { pal.accent } else { pal.dim };
                        p.circle_stroke(ic, 4.2, Stroke::new(1.4, icol));
                        p.line_segment(
                            [ic + egui::vec2(3.0, 3.0), ic + egui::vec2(5.8, 5.8)],
                            Stroke::new(1.4, icol),
                        );
                        p.text(
                            egui::pos2(rect.left() + 27.0, rect.center().y),
                            Align2::LEFT_CENTER,
                            "搜索 报文 / 信号 / 节点 / 属性…",
                            FontId::proportional(12.0),
                            pal.dim,
                        );
                        p.text(
                            egui::pos2(rect.right() - 8.0, rect.center().y),
                            Align2::RIGHT_CENTER,
                            "Ctrl+K",
                            FontId::proportional(10.5),
                            pal.dim,
                        );
                        if resp.clicked() {
                            open_search = true;
                        }
                        resp.on_hover_text("点击打开全局搜索（Ctrl+K）");

                        let fcol = if self.dirty { pal.warn } else { pal.dim };
                        let gal = ui.painter().layout_no_wrap(
                            title.clone(),
                            FontId::proportional(12.0),
                            fcol,
                        );
                        let (r2, _) = ui.allocate_exact_size(
                            egui::vec2(gal.size().x + 16.0, 20.0),
                            Sense::hover(),
                        );
                        let p2 = ui.painter_at(r2);
                        p2.circle_filled(
                            egui::pos2(r2.left() + 4.0, r2.center().y),
                            3.0,
                            if self.dirty { pal.warn } else { pal.ok },
                        );
                        p2.galley(
                            egui::pos2(r2.left() + 12.0, r2.center().y - gal.size().y / 2.0),
                            gal,
                            fcol,
                        );
                    });
                });
            });

        egui::Panel::top("editor_toolbar")
            .frame(
                egui::Frame::new()
                    .fill(pal.card)
                    .inner_margin(Margin::symmetric(10, 5)),
            )
            .show(ui, |ui| {
                let full = ui.max_rect().expand2(egui::vec2(10.0, 5.0));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    if toolbar_button(ui, &pal, ToolIcon::Open, "打开").clicked() {
                        act = Some(Action::OpenFile);
                    }
                    if toolbar_button(ui, &pal, ToolIcon::Save, "保存").clicked() {
                        act = Some(Action::Save);
                    }
                    toolbar_sep(ui, &pal);
                    if toolbar_button(ui, &pal, ToolIcon::Check, "校验").clicked() {
                        act = Some(Action::ShowValidate);
                    }
                    if toolbar_button(ui, &pal, ToolIcon::Diff, "Diff 对比").clicked() {
                        act = Some(Action::ShowDiff);
                    }
                });
                ui.painter()
                    .with_clip_rect(full)
                    .hline(full.x_range(), full.bottom() - 0.5, Stroke::new(1.0, pal.border));
            });

        if let Some(t) = pick_theme {
            if t != self.theme {
                self.apply_theme(ui.ctx(), t);
            }
        }
        if open_search {
            self.open_palette();
        }
        if let Some(a) = act {
            self.request_action(a);
        }
    }

    fn show_status(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        egui::Panel::bottom("editor_status")
            .frame(
                egui::Frame::new()
                    .fill(pal.header)
                    .inner_margin(Margin::symmetric(10, 4)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let color = if self.status_err { pal.err } else { pal.dim };
                    let sigs: usize = self.db.messages.iter().map(|m| m.signals.len()).sum();
                    let stats = format!(
                        "报文 {} · 信号 {} · 节点 {} · 属性 {} · 值表 {}",
                        self.db.messages.len(),
                        sigs,
                        self.db.nodes.len(),
                        self.db.attr_defs.len(),
                        self.db.value_tables.len()
                    );
                    let stats_w = ui
                        .painter()
                        .layout_no_wrap(stats.clone(), FontId::proportional(12.0), pal.dim)
                        .size()
                        .x;
                    let extra = if self.dirty { 56.0 } else { 0.0 };
                    let left_w = (ui.available_width() - stats_w - extra - 16.0).max(80.0);
                    let resp = ui.add_sized(
                        [left_w, 18.0],
                        egui::Label::new(
                            RichText::new(&self.status).color(color).size(12.0),
                        )
                        .truncate(),
                    );
                    if resp.hovered() {
                        resp.on_hover_text(&self.status);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(stats).color(pal.dim).size(12.0));
                        if self.dirty {
                            ui.label(RichText::new("未保存").color(pal.warn).size(12.0));
                        }
                    });
                });
            });
    }

    fn show_tree(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let rows = self.build_rows();
        let mut clicked: Option<Selection> = None;
        let mut toggle: Option<TreeToggle> = None;
        let scroll_row = self.pending_scroll_row.take();
        let db = &self.db;
        let expanded = &self.expanded;
        let node_open = &self.node_open;
        let tx_open = &self.node_tx_open;
        let rx_open = &self.node_rx_open;
        let orphan_open = self.orphan_open;
        let sections_open = self.open_nodes || self.open_attrs || self.open_tables;
        let sel = self.selection.clone();
        let mut scroll = egui::ScrollArea::vertical().auto_shrink([false, false]);
        if let Some(ri) = scroll_row {
            scroll = scroll.vertical_scroll_offset((ri as f32 * TREE_ROW_H - 80.0).max(0.0));
        }
        scroll.show_rows(ui, TREE_ROW_H, rows.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for ri in range {
                let row = rows[ri];
                let (rect, resp) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), TREE_ROW_H),
                    Sense::click(),
                );
                let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                let is_sel = Self::row_matches(&row, &sel);
                let painter = ui.painter_at(rect);
                let hl = egui::Rect::from_min_max(
                    egui::pos2(rect.left() + 2.0, rect.top() + 1.0),
                    egui::pos2(rect.right() - 2.0, rect.bottom() - 1.0),
                );
                if is_sel {
                    painter.rect_filled(hl, CornerRadius::same(4), pal.sel);
                } else if resp.hovered() {
                    painter.rect_filled(hl, CornerRadius::same(4), pal.hover);
                }
                let indent = match row {
                    TreeRow::Root => 8.0,
                    TreeRow::Section(_) => 10.0,
                    TreeRow::Node(_) | TreeRow::OrphanHeader => 22.0,
                    TreeRow::NodeGroup { .. } => 34.0,
                    TreeRow::Message(mi) => {
                        if msg_in_node_group(db, mi) {
                            46.0
                        } else {
                            34.0
                        }
                    }
                    TreeRow::Signal(mi, _) => {
                        if msg_in_node_group(db, mi) {
                            68.0
                        } else {
                            56.0
                        }
                    }
                    TreeRow::Attribute(_) | TreeRow::Table(_) => 22.0,
                    TreeRow::Placeholder => 46.0,
                };
                let cy = rect.center().y;
                let mut tx = rect.left() + indent;
                let mut box_rect: Option<egui::Rect> = None;
                let mut click_sel: Option<Selection> = None;
                let mut row_toggle: Option<TreeToggle> = None;
                match row {
                    TreeRow::Root => {
                        box_rect = Some(paint_pm_box(
                            &painter,
                            egui::pos2(tx + 6.0, cy),
                            sections_open,
                            pal.dim,
                        ));
                        tx += 18.0;
                        let name_gal = painter.layout_no_wrap(
                            "Network".to_owned(),
                            FontId::proportional(13.0),
                            pal.text,
                        );
                        let nw = name_gal.size().x;
                        painter.galley(
                            egui::pos2(tx, cy - name_gal.size().y / 2.0),
                            name_gal,
                            pal.text,
                        );
                        tx += nw + 8.0;
                        painter.with_clip_rect(rect).text(
                            egui::pos2(tx, cy),
                            Align2::LEFT_CENTER,
                            db.name.as_str(),
                            FontId::proportional(11.5),
                            pal.dim,
                        );
                        click_sel = Some(Selection::Network);
                        row_toggle = Some(TreeToggle::Root);
                    }
                    TreeRow::Section(sec) => {
                        let (title, open) = match sec {
                            Section::Nodes => {
                                (format!("节点 ({})", db.nodes.len()), self.open_nodes)
                            }
                            Section::Attrs => (
                                format!("属性定义 ({})", db.attr_defs.len()),
                                self.open_attrs,
                            ),
                            Section::Tables => (
                                format!("值表 ({})", db.value_tables.len()),
                                self.open_tables,
                            ),
                        };
                        box_rect = Some(paint_pm_box(
                            &painter,
                            egui::pos2(tx + 6.0, cy),
                            open,
                            pal.dim,
                        ));
                        tx += 18.0;
                        painter.text(
                            egui::pos2(tx, cy),
                            Align2::LEFT_CENTER,
                            title,
                            FontId::proportional(12.0),
                            pal.dim,
                        );
                        row_toggle = Some(TreeToggle::Section(sec));
                    }
                    TreeRow::Node(ni) => {
                        if let Some(n) = db.nodes.get(ni) {
                            let open = node_open.contains(&ni);
                            box_rect = Some(paint_pm_box(
                                &painter,
                                egui::pos2(tx + 6.0, cy),
                                open,
                                pal.dim,
                            ));
                            tx += 18.0;
                            let dot = egui::Rect::from_center_size(
                                egui::pos2(tx + 3.0, cy),
                                egui::vec2(6.0, 6.0),
                            );
                            painter.rect_filled(
                                dot,
                                CornerRadius::same(3),
                                kind_color(search::Kind::Node),
                            );
                            tx += 14.0;
                            let name_gal = painter.layout_no_wrap(
                                n.name.clone(),
                                FontId::proportional(13.0),
                                pal.text,
                            );
                            let nw = name_gal.size().x;
                            painter.galley(
                                egui::pos2(tx, cy - name_gal.size().y / 2.0),
                                name_gal,
                                pal.text,
                            );
                            tx += nw + 8.0;
                            let txc = node_tx_list(db, ni).len();
                            let rxc = node_rx_list(db, ni).len();
                            painter.with_clip_rect(rect).text(
                                egui::pos2(tx, cy),
                                Align2::LEFT_CENTER,
                                format!("TX {txc} · RX {rxc}"),
                                FontId::monospace(10.5),
                                pal.dim,
                            );
                            click_sel = Some(Selection::Node(ni));
                            row_toggle = Some(TreeToggle::Node(ni));
                        }
                    }
                    TreeRow::NodeGroup { node, rx } => {
                        let (count, open, label, tcol) = if rx {
                            (
                                node_rx_list(db, node).len(),
                                rx_open.contains(&node),
                                "RX MSG",
                                pal.dim,
                            )
                        } else {
                            (
                                node_tx_list(db, node).len(),
                                tx_open.contains(&node),
                                "TX MSG",
                                pal.accent,
                            )
                        };
                        box_rect = Some(paint_pm_box(
                            &painter,
                            egui::pos2(tx + 6.0, cy),
                            open,
                            pal.dim,
                        ));
                        tx += 18.0;
                        painter.text(
                            egui::pos2(tx, cy),
                            Align2::LEFT_CENTER,
                            format!("{label} ({count})"),
                            FontId::proportional(12.0),
                            tcol,
                        );
                        row_toggle = Some(if rx {
                            TreeToggle::Rx(node)
                        } else {
                            TreeToggle::Tx(node)
                        });
                    }
                    TreeRow::OrphanHeader => {
                        let count = orphan_msg_list(db).len();
                        box_rect = Some(paint_pm_box(
                            &painter,
                            egui::pos2(tx + 6.0, cy),
                            orphan_open,
                            pal.dim,
                        ));
                        tx += 18.0;
                        painter.text(
                            egui::pos2(tx, cy),
                            Align2::LEFT_CENTER,
                            format!("未归类报文 ({count})"),
                            FontId::proportional(12.0),
                            pal.dim,
                        );
                        row_toggle = Some(TreeToggle::Orphan);
                    }
                    TreeRow::Message(mi) => {
                        if let Some(m) = db.messages.get(mi) {
                            let open = expanded.contains(&mi);
                            box_rect = Some(paint_pm_box(
                                &painter,
                                egui::pos2(tx + 6.0, cy),
                                open,
                                pal.dim,
                            ));
                            tx += 18.0;
                            let name_gal = painter.layout_no_wrap(
                                m.name.clone(),
                                FontId::proportional(13.0),
                                pal.text,
                            );
                            let nw = name_gal.size().x;
                            painter.galley(
                                egui::pos2(tx, cy - name_gal.size().y / 2.0),
                                name_gal,
                                pal.text,
                            );
                            tx += nw + 6.0;
                            let badge_color = if m.fd { pal.accent } else { pal.dim };
                            painter.with_clip_rect(rect).text(
                                egui::pos2(tx, cy),
                                Align2::LEFT_CENTER,
                                format!("0x{:X} · {}B · {}", m.id, m.dlc, m.signals.len()),
                                FontId::proportional(11.0),
                                badge_color,
                            );
                            click_sel = Some(Selection::Message(mi));
                            row_toggle = Some(TreeToggle::Msg(mi));
                        }
                    }
                    TreeRow::Signal(mi, si) => {
                        if let Some(s) = db.messages.get(mi).and_then(|m| m.signals.get(si)) {
                            let dot = egui::Rect::from_center_size(
                                egui::pos2(tx + 3.0, cy),
                                egui::vec2(6.0, 6.0),
                            );
                            painter.rect_filled(dot, CornerRadius::same(3), sig_color(si));
                            tx += 14.0;
                            let name_gal = painter.layout_no_wrap(
                                s.name.clone(),
                                FontId::proportional(12.5),
                                pal.text,
                            );
                            let nw = name_gal.size().x;
                            painter.galley(
                                egui::pos2(tx, cy - name_gal.size().y / 2.0),
                                name_gal,
                                pal.text,
                            );
                            tx += nw + 8.0;
                            let mux = match &s.mux {
                                MuxType::None => String::new(),
                                MuxType::Multiplexor => " M".into(),
                                MuxType::Multiplexed(v) => format!(" m{v}"),
                                MuxType::MultiplexedAndMultiplexor(v) => format!(" m{v}M"),
                            };
                            painter.with_clip_rect(rect).text(
                                egui::pos2(tx, cy),
                                Align2::LEFT_CENTER,
                                format!(
                                    "{}|{}@{}{}",
                                    s.start_bit,
                                    s.length,
                                    if s.little_endian { "1" } else { "0" },
                                    mux
                                ),
                                FontId::monospace(10.5),
                                pal.dim,
                            );
                            click_sel = Some(Selection::Signal(mi, si));
                        }
                    }
                    TreeRow::Placeholder => {
                        painter.text(
                            egui::pos2(tx, cy),
                            Align2::LEFT_CENTER,
                            "（无）",
                            FontId::proportional(12.0),
                            pal.dim,
                        );
                    }
                    TreeRow::Attribute(ai) => {
                        if let Some(d) = db.attr_defs.get(ai) {
                            let dot = egui::Rect::from_center_size(
                                egui::pos2(tx + 3.0, cy),
                                egui::vec2(6.0, 6.0),
                            );
                            painter.rect_filled(
                                dot,
                                CornerRadius::same(3),
                                kind_color(search::Kind::Attribute),
                            );
                            tx += 14.0;
                            let name_gal = painter.layout_no_wrap(
                                d.name.clone(),
                                FontId::proportional(12.5),
                                pal.text,
                            );
                            let nw = name_gal.size().x;
                            painter.galley(
                                egui::pos2(tx, cy - name_gal.size().y / 2.0),
                                name_gal,
                                pal.text,
                            );
                            tx += nw + 6.0;
                            painter.with_clip_rect(rect).text(
                                egui::pos2(tx, cy),
                                Align2::LEFT_CENTER,
                                &d.value_type,
                                FontId::monospace(10.5),
                                pal.dim,
                            );
                            click_sel = Some(Selection::Attribute(ai));
                        }
                    }
                    TreeRow::Table(ti) => {
                        if let Some(v) = db.value_tables.get(ti) {
                            painter.text(
                                egui::pos2(tx, cy),
                                Align2::LEFT_CENTER,
                                format!("{} ({})", v.name, v.entries.len()),
                                FontId::proportional(12.5),
                                pal.text,
                            );
                            click_sel = Some(Selection::ValueTable(ti));
                        }
                    }
                }
                if resp.clicked() {
                    let on_box = resp
                        .interact_pointer_pos()
                        .map_or(false, |p| box_rect.map_or(false, |r| r.contains(p)));
                    if on_box || click_sel.is_none() {
                        if let Some(t) = row_toggle {
                            toggle = Some(t);
                        }
                    } else if let Some(s) = click_sel {
                        clicked = Some(s);
                    }
                }
            }
        });
        if let Some(t) = toggle {
            match t {
                TreeToggle::Root => {
                    let open = !sections_open;
                    self.open_nodes = open;
                    self.open_attrs = open;
                    self.open_tables = open;
                }
                TreeToggle::Section(sec) => match sec {
                    Section::Nodes => self.open_nodes = !self.open_nodes,
                    Section::Attrs => self.open_attrs = !self.open_attrs,
                    Section::Tables => self.open_tables = !self.open_tables,
                },
                TreeToggle::Node(ni) => toggle_set(&mut self.node_open, ni),
                TreeToggle::Tx(ni) => toggle_set(&mut self.node_tx_open, ni),
                TreeToggle::Rx(ni) => toggle_set(&mut self.node_rx_open, ni),
                TreeToggle::Orphan => self.orphan_open = !self.orphan_open,
                TreeToggle::Msg(mi) => toggle_set(&mut self.expanded, mi),
            }
        }
        if let Some(selection) = clicked {
            self.selection = selection;
        }
    }

    fn show_detail(&mut self, ui: &mut egui::Ui) {
        match self.selection.clone() {
            Selection::Network => self.detail_network(ui),
            sel => {
                egui::ScrollArea::vertical()
                    .id_salt("detail_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| match sel {
                        Selection::Message(mi) => self.detail_message(ui, mi),
                        Selection::Node(ni) => self.detail_node(ui, ni),
                        Selection::Signal(mi, si) => self.detail_signal(ui, mi, si),
                        Selection::Attribute(ai) => self.detail_attribute(ui, ai),
                        Selection::ValueTable(ti) => self.detail_value_table(ui, ti),
                        Selection::Network => {}
                    });
            }
        }
    }

    fn detail_network(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let sigs: usize = self.db.messages.iter().map(|m| m.signals.len()).sum();
        ui.horizontal(|ui| {
            ui.label(RichText::new("网络总览").size(18.0).strong());
            ui.label(
                RichText::new(format!(
                    "报文 {} · 信号 {} · 节点 {} · 属性定义 {} · 值表 {}",
                    self.db.messages.len(),
                    sigs,
                    self.db.nodes.len(),
                    self.db.attr_defs.len(),
                    self.db.value_tables.len()
                ))
                .color(pal.dim)
                .size(12.0),
            );
        });
        ui.label(
            RichText::new(if self.has_file() {
                self.db.path.display().to_string()
            } else {
                "未保存的新建 DBC".into()
            })
            .color(pal.dim)
            .size(11.5),
        );
        ui.add_space(4.0);
        let bl = busload::dbc_static_busload_with_rates(&self.db, self.busload_nom, self.busload_data);
        let manual_nom = self.busload_nom.is_some();
        let manual_data = self.busload_data.is_some();
        let nominal_txt = bl
            .nominal_bitrate
            .map(busload::format_bitrate)
            .unwrap_or_else(|| "未声明（BS_ / Baudrate）".into());
        let data_txt = bl
            .data_bitrate
            .map(busload::format_bitrate)
            .unwrap_or_else(|| "未声明（DataRate）".into());
        let mut open_busload_dialog = false;
        let mut clear_manual_rates = false;
        egui::Frame::new()
            .fill(pal.card)
            .stroke(Stroke::new(1.0, pal.border))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("静态 Busload").strong().color(pal.text).size(13.0));
                    match bl.total_pct {
                        Some(p) => ui.label(
                            RichText::new(format!("{:.2}%", p)).strong().color(pal.accent).size(14.0),
                        ),
                        None => ui.label(RichText::new("—").strong().color(pal.dim).size(14.0)),
                    };
                    ui.label(
                        RichText::new(format!(
                            "{} 报文参与周期计算 / {} 报文跳过",
                            bl.counted, bl.skipped
                        ))
                        .color(pal.dim)
                        .size(11.5),
                    );
                    ui.add_space(6.0);
                    if ghost_button(ui, "设置波特率…", pal.accent) {
                        open_busload_dialog = true;
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "总线类型：{}",
                            if bl.is_fd { "CAN FD" } else { "CAN" }
                        ))
                        .color(pal.dim)
                        .size(11.5),
                    );
                    ui.label(
                        RichText::new(format!(
                            "标称波特率：{nominal_txt}{}",
                            if manual_nom { "（手动）" } else { "" }
                        ))
                        .color(if manual_nom { pal.accent } else { pal.dim })
                        .size(11.5),
                    );
                    if bl.is_fd {
                        ui.label(
                            RichText::new(format!(
                                "数据波特率：{data_txt}{}",
                                if manual_data { "（手动）" } else { "" }
                            ))
                            .color(if manual_data { pal.accent } else { pal.dim })
                            .size(11.5),
                        );
                    }
                    ui.label(
                        RichText::new("按 GenMsgCycleTime 与 DLC 估算，位填充 ×1.1")
                            .color(pal.dim)
                            .size(11.5),
                    );
                    if (manual_nom || manual_data) && ghost_button(ui, "恢复 DBC 值", pal.dim) {
                        clear_manual_rates = true;
                    }
                });
                let fast_only = bl.fast_only_excluded;
                let mut reasons: Vec<&str> = Vec::new();
                for it in &bl.items {
                    if let Some(r) = it.skip_reason.as_deref() {
                        for token in r.split('、') {
                            if token.contains("GenMsgCycleTimeFast") {
                                continue;
                            }
                            if !reasons.contains(&token) {
                                reasons.push(token);
                            }
                        }
                    }
                }
                let other_skipped = bl.skipped.saturating_sub(fast_only);
                if bl.total_pct.is_none() {
                    let reason = if reasons.is_empty() {
                        "没有可计入的周期报文".to_string()
                    } else {
                        reasons.join("、")
                    };
                    let hint = if reason.contains("波特率") {
                        "（点击「设置波特率…」手动填写后计算）"
                    } else {
                        ""
                    };
                    ui.label(
                        RichText::new(format!("无法计算：{reason}{hint}"))
                            .color(pal.warn)
                            .size(11.5),
                    );
                } else if other_skipped > 0 && !reasons.is_empty() {
                    ui.label(
                        RichText::new(format!(
                            "跳过 {other_skipped} 条：{}",
                            reasons.join("、")
                        ))
                        .color(pal.dim)
                        .size(11.5),
                    );
                }
                if fast_only > 0 {
                    ui.label(
                        RichText::new(format!(
                            "提示：{fast_only} 条事件报文仅有 GenMsgCycleTimeFast（无 GenMsgCycleTime），未纳入周期负载计算"
                        ))
                        .color(pal.warn)
                        .size(11.5),
                    );
                }
                egui::CollapsingHeader::new(format!("按报文明细（{} 个报文）", bl.items.len()))
                    .id_salt("busload_items")
                    .default_open(false)
                    .show(ui, |ui| {
                        let table = TableBuilder::new(ui)
                            .id_salt("busload_table")
                            .striped(true)
                            .cell_layout(Layout::left_to_right(Align::Center))
                            .max_scroll_height(240.0)
                            .column(Column::initial(150.0).at_least(60.0).clip(true))
                            .column(Column::initial(78.0).at_least(44.0).clip(true))
                            .column(Column::initial(70.0).at_least(44.0).clip(true))
                            .column(Column::initial(52.0).at_least(36.0).clip(true))
                            .column(Column::initial(74.0).at_least(48.0).clip(true))
                            .column(Column::initial(72.0).at_least(48.0).clip(true))
                            .column(Column::remainder().at_least(90.0).clip(true));
                        table
                            .header(22.0, |mut header| {
                                for t in [
                                    "报文", "ID", "周期(ms)", "字节", "帧位数", "负载(%)", "说明",
                                ] {
                                    header.col(|ui| {
                                        ui.label(
                                            RichText::new(t).strong().color(pal.dim).size(11.5),
                                        );
                                    });
                                }
                            })
                            .body(|body| {
                                body.rows(20.0, bl.items.len(), |mut row| {
                                    let it = &bl.items[row.index()];
                                    row.col(|ui| {
                                        ui.add(
                                            egui::Label::new(RichText::new(&it.name).size(11.5))
                                                .truncate(),
                                        );
                                    });
                                    row.col(|ui| {
                                        let id = if it.extended {
                                            format!("{:08X}", it.id)
                                        } else {
                                            format!("{:03X}", it.id)
                                        };
                                        ui.label(RichText::new(id).monospace().size(11.0));
                                    });
                                    row.col(|ui| {
                                        let c = it
                                            .cycle_ms
                                            .map(|c| format!("{:.0}", c))
                                            .unwrap_or_else(|| "—".into());
                                        ui.label(RichText::new(c).monospace().size(11.0));
                                    });
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(format!("{}", it.payload_len))
                                                .monospace()
                                                .size(11.0),
                                        );
                                    });
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{:.0}",
                                                it.nominal_bits + it.data_bits
                                            ))
                                            .monospace()
                                            .size(11.0),
                                        );
                                    });
                                    row.col(|ui| {
                                        let p = it
                                            .load_pct
                                            .map(|p| format!("{:.2}", p))
                                            .unwrap_or_else(|| "—".into());
                                        ui.label(RichText::new(p).monospace().size(11.0));
                                    });
                                    row.col(|ui| {
                                        let note = it.skip_reason.clone().unwrap_or_else(|| {
                                            if it.fd {
                                                if it.brs {
                                                    "CAN FD / BRS".into()
                                                } else {
                                                    "CAN FD".into()
                                                }
                                            } else {
                                                "CAN".into()
                                            }
                                        });
                                        ui.label(RichText::new(note).color(pal.dim).size(11.0));
                                    });
                                });
                            });
                    });
            });
        if open_busload_dialog {
            self.open_busload_dialog();
        } else if clear_manual_rates {
            self.busload_nom = None;
            self.busload_data = None;
            self.status = "已恢复 DBC 声明波特率".into();
            self.status_err = false;
        }
        ui.add_space(4.0);
        egui::CollapsingHeader::new("网络注释 / 网络属性 (CM_ / BA_)")
            .id_salt("net_props")
            .default_open(false)
            .show(ui, |ui| {
                let mut changed = false;
                let defs = self.db.attr_defs.clone();
                let mut choices = std::mem::take(&mut self.attr_add_choice);
                {
                    let resp = ui.add(
                        egui::TextEdit::multiline(&mut self.db.network_comment)
                            .desired_rows(2)
                            .desired_width(f32::INFINITY),
                    );
                    changed |= resp.changed();
                    ui.add_space(4.0);
                    attr_editor_ui(
                        ui,
                        &pal,
                        &mut self.db.network_attrs,
                        &defs,
                        "",
                        "NET",
                        &mut choices,
                        &mut changed,
                    );
                }
                self.attr_add_choice = choices;
                if changed {
                    self.mark_dirty();
                }
            });
        ui.add_space(4.0);
        section_heading(
            ui,
            &pal,
            &format!("全部信号 ({sigs} 个)"),
            "单元格可直接编辑；点报文名进入报文视图，点信号名进入详情（名称/接收方/值表/属性/注释）",
        );
        ui.add_space(2.0);
        let mut rows: Vec<(usize, usize)> = Vec::with_capacity(sigs);
        for (mi, m) in self.db.messages.iter().enumerate() {
            for si in 0..m.signals.len() {
                rows.push((mi, si));
            }
        }
        let sel = match self.selection {
            Selection::Signal(mi, si) => Some((mi, si)),
            _ => None,
        };
        let avail_h = ui.available_height().max(180.0);
        let out = editable_signal_table(ui, &pal, &mut self.db, &rows, true, sel, avail_h);
        if out.changed {
            self.mark_dirty();
        }
        if let Some(mi) = out.open_message {
            self.focus_selection(Selection::Message(mi));
        }
        if let Some((mi, si)) = out.open_signal {
            self.focus_selection(Selection::Signal(mi, si));
        }
    }

    fn detail_node(&mut self, ui: &mut egui::Ui, ni: usize) {
        let pal = self.palette();
        if ni >= self.db.nodes.len() {
            self.selection = Selection::Network;
            return;
        }
        let node_names: Vec<String> = self.db.nodes.iter().map(|n| n.name.clone()).collect();
        let defs = self.db.attr_defs.clone();
        let mut choices = std::mem::take(&mut self.attr_add_choice);
        let mut changed = false;
        let mut delete = false;
        let mut rename: Option<(String, String)> = None;
        {
            let node = &mut self.db.nodes[ni];
            ui.horizontal(|ui| {
                ui.label(RichText::new("节点").size(18.0).strong());
                ui.label(RichText::new(format!("#{}", ni + 1)).color(pal.dim));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ghost_button(ui, "删除节点", pal.err) {
                        delete = true;
                    }
                });
            });
            ui.add_space(6.0);
            egui::Grid::new(("node_form", ni))
                .num_columns(2)
                .spacing([10.0, 8.0])
                .show(ui, |ui| {
                    ui.label("名称");
                    let old = node.name.clone();
                    let resp = ui.add(egui::TextEdit::singleline(&mut node.name).desired_width(280.0));
                    if resp.changed() {
                        changed = true;
                        if !old.is_empty() && !node.name.is_empty() && old != node.name {
                            rename = Some((old, node.name.clone()));
                        }
                    }
                    ui.end_row();
                });
            ui.label(RichText::new("注释 (CM_)").strong());
            if ui
                .add(
                    egui::TextEdit::multiline(&mut node.comment)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY),
                )
                .changed()
            {
                changed = true;
            }
            ui.add_space(6.0);
            ui.label(RichText::new("节点属性 (BA_ BU_)").strong());
            attr_editor_ui(
                ui,
                &pal,
                &mut node.attrs,
                &defs,
                "BU_",
                &format!("BU_{ni}"),
                &mut choices,
                &mut changed,
            );
        }
        self.attr_add_choice = choices;
        if let Some((old, new)) = rename {
            let _ = &node_names;
            for m in &mut self.db.messages {
                if m.sender == old {
                    m.sender = new.clone();
                }
                for s in &mut m.signals {
                    for r in &mut s.receivers {
                        if *r == old {
                            *r = new.clone();
                        }
                    }
                }
            }
        }
        if changed {
            self.mark_dirty();
        }
        if delete {
            self.request_action(Action::DeleteNode(ni));
        }
    }

    fn detail_message(&mut self, ui: &mut egui::Ui, mi: usize) {
        let pal = self.palette();
        if mi >= self.db.messages.len() {
            self.selection = Selection::Network;
            return;
        }
        let node_names: Vec<String> = self.db.nodes.iter().map(|n| n.name.clone()).collect();
        let defs = self.db.attr_defs.clone();
        let mut choices = std::mem::take(&mut self.attr_add_choice);
        let mut changed = false;
        let mut delete = false;
        let mut add_signal = false;
        let cur_id = self.db.messages[mi].id;
        if self.id_buf_for != Some((mi, cur_id)) {
            self.id_buf = format!("0x{:X}", cur_id);
            self.id_buf_for = Some((mi, cur_id));
            self.id_buf_err = false;
        }
        let mut id_buf = std::mem::take(&mut self.id_buf);
        let mut id_err = self.id_buf_err;
        let mut layout_click: Option<usize> = None;
        let mut tab = self.msg_tab;
        {
            let m = &mut self.db.messages[mi];
            ui.horizontal(|ui| {
                ui.label(RichText::new("报文").size(18.0).strong());
                ui.label(RichText::new(format!("0x{:X}", m.id)).color(pal.accent).strong());
                ui.label(RichText::new(&m.name).size(15.0).color(pal.dim));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ghost_button(ui, "删除报文", pal.err) {
                        delete = true;
                    }
                    if ghost_button(ui, "＋ 新增信号", pal.accent) {
                        add_signal = true;
                    }
                });
            });
            ui.add_space(2.0);
            tab_strip(ui, &pal, &mut tab, &["报文 / 信号", "Layout 位图"]);
            ui.add_space(10.0);
            if tab == 1 {
                section_heading(
                    ui,
                    &pal,
                    "Layout 位图",
                    "列=bit 7..0，行=Byte；同色连成一块=同一信号；红框=位重叠；双击信号进入详细编辑",
                );
                ui.add_space(6.0);
                if m.signals.is_empty() {
                    ui.label(
                        RichText::new("该报文暂无信号，切换到「报文 / 信号」添加信号。")
                            .color(pal.dim),
                    );
                } else {
                    let sel_sig = match self.selection {
                        Selection::Signal(sm, ss) if sm == mi => Some(ss),
                        _ => None,
                    };
                    let max_h = ui.available_height().max(220.0);
                    layout_click = draw_signal_layout(ui, &pal, m, sel_sig, max_h);
                }
            } else {
                egui::Grid::new(("msg_form", mi))
                    .num_columns(4)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("ID (hex/dec)");
                        let resp = ui.add(egui::TextEdit::singleline(&mut id_buf).desired_width(100.0));
                        if resp.changed() {
                            id_err = false;
                            if let Some(new_id) = parse_id_text(&id_buf) {
                                if new_id != m.id {
                                    m.id = new_id;
                                    changed = true;
                                }
                            } else {
                                id_err = true;
                            }
                        }
                        ui.label(if id_err {
                            RichText::new("无效 ID").color(pal.err).size(11.5)
                        } else {
                            RichText::new("").size(11.5)
                        });
                        ui.end_row();

                        ui.label("名称");
                        let resp = ui.add(egui::TextEdit::singleline(&mut m.name).desired_width(220.0));
                        if resp.changed() {
                            changed = true;
                        }
                        ui.label("DLC (字节)");
                        let resp = ui.add(egui::DragValue::new(&mut m.dlc).speed(1));
                        if resp.changed() {
                            changed = true;
                            if m.dlc > 8 {
                                m.fd = true;
                            }
                        }
                        ui.end_row();

                        ui.label("发送者");
                        let sender_cur = if m.sender.is_empty() {
                            "(未指定)".to_string()
                        } else {
                            m.sender.clone()
                        };
                        egui::ComboBox::from_id_salt(("sender", mi))
                            .selected_text(sender_cur)
                            .width(150.0)
                            .show_ui(ui, |ui| {
                                if ui.selectable_label(m.sender.is_empty(), "(未指定)").clicked() {
                                    if !m.sender.is_empty() {
                                        m.sender.clear();
                                        changed = true;
                                    }
                                }
                                for n in &node_names {
                                    if ui.selectable_label(m.sender == *n, n).clicked() && m.sender != *n {
                                        m.sender = n.clone();
                                        changed = true;
                                    }
                                }
                            });
                        ui.label("帧类型");
                        ui.horizontal(|ui| {
                            if ui.checkbox(&mut m.extended, "扩展帧 (29-bit)").changed() {
                                changed = true;
                            }
                            if ui.checkbox(&mut m.fd, "CAN FD").changed() {
                                changed = true;
                            }
                        });
                        ui.end_row();
                    });
                ui.add_space(2.0);
                ui.label(RichText::new("注释 (CM_)").strong());
                if ui
                    .add(
                        egui::TextEdit::multiline(&mut m.comment)
                            .desired_rows(2)
                            .desired_width(f32::INFINITY),
                    )
                    .changed()
                {
                    changed = true;
                }
                ui.add_space(6.0);
                egui::CollapsingHeader::new("报文属性 (BA_ BO_)")
                    .id_salt(("msg_props", mi))
                    .default_open(false)
                    .show(ui, |ui| {
                        attr_editor_ui(
                            ui,
                            &pal,
                            &mut m.attrs,
                            &defs,
                            "BO_",
                            &format!("BO_{mi}"),
                            &mut choices,
                            &mut changed,
                        );
                    });
                ui.add_space(12.0);
                section_heading(
                    ui,
                    &pal,
                    &format!("信号 ({} 个)", m.signals.len()),
                    "单元格可直接编辑；点信号名进入详情（名称/接收方/值表/属性/注释）",
                );
            }
        }
        self.msg_tab = tab;
        self.id_buf = id_buf;
        self.id_buf_err = id_err;
        let new_id = self.db.messages[mi].id;
        if new_id != cur_id {
            self.id_buf_for = Some((mi, new_id));
            self.id_buf = format!("0x{:X}", new_id);
            self.db.rebuild_index();
        }
        self.attr_add_choice = choices;
        if changed {
            self.mark_dirty();
        }
        if delete {
            self.request_action(Action::DeleteMessage(mi));
            return;
        }
        if add_signal {
            let form = NewSignalForm::for_message(&self.db.messages[mi], mi);
            self.new_signal = Some(form);
        }
        if tab == 1 {
            if let Some(si) = layout_click {
                self.focus_selection(Selection::Signal(mi, si));
            }
            return;
        }
        let sig_count = self.db.messages[mi].signals.len();
        if sig_count == 0 {
            ui.add_space(4.0);
            ui.label(RichText::new("该报文暂无信号，点击右上角「＋ 新增信号」添加。").color(pal.dim));
        } else {
            ui.add_space(4.0);
            let rows: Vec<(usize, usize)> = (0..sig_count).map(|si| (mi, si)).collect();
            let sel_sig = match self.selection {
                Selection::Signal(sm, ss) if sm == mi => Some(ss),
                _ => None,
            };
            let table_h = (sig_count as f32 * 28.0 + 32.0)
                .clamp(140.0, ui.available_height().max(180.0));
            let out = editable_signal_table(
                ui,
                &pal,
                &mut self.db,
                &rows,
                false,
                sel_sig.map(|s| (mi, s)),
                table_h,
            );
            if out.changed {
                self.mark_dirty();
            }
            if let Some((m, s)) = out.open_signal {
                self.focus_selection(Selection::Signal(m, s));
            }
        }
    }

    fn detail_signal(&mut self, ui: &mut egui::Ui, mi: usize, si: usize) {
        let pal = self.palette();
        let valid = self
            .db
            .messages
            .get(mi)
            .and_then(|m| m.signals.get(si))
            .is_some();
        if !valid {
            self.selection = Selection::Network;
            return;
        }
        let msg_name = self.db.messages[mi].name.clone();
        let node_names: Vec<String> = self.db.nodes.iter().map(|n| n.name.clone()).collect();
        let global_tables = self.db.value_tables.clone();
        let defs = self.db.attr_defs.clone();
        let mut choices = std::mem::take(&mut self.attr_add_choice);
        let mut changed = false;
        let mut delete = false;
        let mut back = false;
        {
            let s = &mut self.db.messages[mi].signals[si];
            ui.horizontal(|ui| {
                if ghost_button(ui, "← 返回报文", pal.accent) {
                    back = true;
                }
                ui.label(RichText::new("信号").size(18.0).strong());
                ui.label(RichText::new(&s.name).size(15.0).color(pal.accent).strong());
                ui.label(RichText::new(format!("@ {msg_name}")).color(pal.dim));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ghost_button(ui, "删除信号", pal.err) {
                        delete = true;
                    }
                });
            });
            ui.add_space(6.0);
            egui::Grid::new(("sig_form", mi, si))
                .num_columns(4)
                .spacing([10.0, 8.0])
                .show(ui, |ui| {
                    ui.label("名称");
                    if ui
                        .add(egui::TextEdit::singleline(&mut s.name).desired_width(220.0))
                        .changed()
                    {
                        changed = true;
                    }
                    ui.label("起始位 / 长度");
                    ui.horizontal(|ui| {
                        if ui
                            .add(egui::DragValue::new(&mut s.start_bit).speed(1))
                            .changed()
                        {
                            changed = true;
                        }
                        ui.label("|");
                        if ui
                            .add(egui::DragValue::new(&mut s.length).speed(1))
                            .changed()
                        {
                            changed = true;
                        }
                    });
                    ui.end_row();

                    ui.label("字节序");
                    let mut le = s.little_endian;
                    egui::ComboBox::from_id_salt(("sig_order", mi, si))
                        .selected_text(if le { "Intel (Little Endian)" } else { "Motorola (Big Endian)" })
                        .width(180.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut le, true, "Intel (Little Endian)");
                            ui.selectable_value(&mut le, false, "Motorola (Big Endian)");
                        });
                    if le != s.little_endian {
                        s.little_endian = le;
                        changed = true;
                    }
                    ui.label("符号");
                    if ui.checkbox(&mut s.signed, "有符号 (signed)").changed() {
                        changed = true;
                    }
                    ui.end_row();

                    ui.label("Factor / Offset");
                    ui.horizontal(|ui| {
                        if ui
                            .add(egui::DragValue::new(&mut s.factor).speed(0.1))
                            .changed()
                        {
                            changed = true;
                        }
                        ui.label(",");
                        if ui
                            .add(egui::DragValue::new(&mut s.offset).speed(0.1))
                            .changed()
                        {
                            changed = true;
                        }
                    });
                    ui.label("Min / Max");
                    ui.horizontal(|ui| {
                        if ui
                            .add(egui::DragValue::new(&mut s.min).speed(1.0))
                            .changed()
                        {
                            changed = true;
                        }
                        ui.label("..");
                        if ui
                            .add(egui::DragValue::new(&mut s.max).speed(1.0))
                            .changed()
                        {
                            changed = true;
                        }
                    });
                    ui.end_row();

                    ui.label("单位");
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut s.unit)
                                .hint_text("如 km/h")
                                .desired_width(140.0),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    ui.label("多路复用 (Multiplexing)");
                    let old_kind = match s.mux {
                        MuxType::None => 0u8,
                        MuxType::Multiplexor => 1,
                        MuxType::Multiplexed(_) => 2,
                        MuxType::MultiplexedAndMultiplexor(_) => 3,
                    };
                    let old_val = match s.mux {
                        MuxType::Multiplexed(v) | MuxType::MultiplexedAndMultiplexor(v) => v,
                        _ => 0,
                    };
                    let mut mk = old_kind;
                    let mut mv = old_val;
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt(("sig_mux", mi, si))
                            .selected_text(match mk {
                                0 => "无",
                                1 => "M 复用器",
                                2 => "mN 被复用",
                                _ => "mNM 复用器+被复用",
                            })
                            .width(170.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut mk, 0, "无");
                                ui.selectable_value(&mut mk, 1, "M 复用器");
                                ui.selectable_value(&mut mk, 2, "mN 被复用");
                                ui.selectable_value(&mut mk, 3, "mNM 复用器+被复用");
                            });
                        if mk == 2 || mk == 3 {
                            ui.label("m =");
                            ui.add(egui::DragValue::new(&mut mv).speed(1.0));
                        }
                        if mk != old_kind || ((mk == 2 || mk == 3) && mv != old_val) {
                            s.mux = match mk {
                                0 => MuxType::None,
                                1 => MuxType::Multiplexor,
                                2 => MuxType::Multiplexed(mv),
                                _ => MuxType::MultiplexedAndMultiplexor(mv),
                            };
                            changed = true;
                        }
                    });
                    ui.end_row();

                    ui.label("接收方 (Receivers)");
                    receivers_editor(
                        ui,
                        &pal,
                        &mut s.receivers,
                        &node_names,
                        &format!("SG_RECV_{mi}_{si}"),
                        &mut changed,
                    );
                    ui.end_row();
                });
            ui.label(RichText::new("注释 (CM_)").strong());
            if ui
                .add(
                    egui::TextEdit::multiline(&mut s.comment)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY),
                )
                .changed()
            {
                changed = true;
            }
            ui.add_space(6.0);
            ui.label(RichText::new("值表 (VAL_)").strong());
            let mut remove_vt: Option<usize> = None;
            for (vi, (k, desc)) in s.value_table.iter_mut().enumerate() {
                ui.push_id(("vt_row", mi, si, vi), |ui| {
                    ui.horizontal(|ui| {
                        if ui.add(egui::DragValue::new(k).speed(1.0)).changed() {
                            changed = true;
                        }
                        if ui
                            .add(
                                egui::TextEdit::singleline(desc)
                                    .hint_text("值描述")
                                    .desired_width(240.0),
                            )
                            .changed()
                        {
                            changed = true;
                        }
                        if ghost_button(ui, "×", pal.dim) {
                            remove_vt = Some(vi);
                        }
                    });
                });
            }
            if let Some(vi) = remove_vt {
                s.value_table.remove(vi);
                changed = true;
            }
            ui.horizontal(|ui| {
                if ghost_button(ui, "＋ 添加值", pal.accent) {
                    let next = s.value_table.iter().map(|(k, _)| *k).max().map(|m| m + 1).unwrap_or(0);
                    s.value_table.push((next, String::new()));
                    changed = true;
                }
                if !global_tables.is_empty() {
                    let vkey = format!("VT_REF_{mi}_{si}");
                    let mut cur = choices.get(&vkey).cloned().unwrap_or_default();
                    egui::ComboBox::from_id_salt(("vt_ref", mi, si))
                        .selected_text(if cur.is_empty() {
                            "引用全局值表…".to_string()
                        } else {
                            cur.clone()
                        })
                        .width(160.0)
                        .show_ui(ui, |ui| {
                            for vt in &global_tables {
                                if ui.selectable_label(cur == vt.name, &vt.name).clicked() {
                                    cur = vt.name.clone();
                                }
                            }
                        });
                    choices.insert(vkey.clone(), cur.clone());
                    if !cur.is_empty() && ghost_button(ui, "应用值表", pal.accent) {
                        if let Some(vt) = global_tables.iter().find(|v| v.name == cur) {
                            s.value_table = vt.entries.clone();
                            changed = true;
                        }
                        choices.remove(&vkey);
                    }
                }
            });
            ui.add_space(6.0);
            ui.label(RichText::new("信号属性 (BA_ SG_)").strong());
            attr_editor_ui(
                ui,
                &pal,
                &mut s.attrs,
                &defs,
                "SG_",
                &format!("SG_{mi}_{si}"),
                &mut choices,
                &mut changed,
            );
        }
        self.attr_add_choice = choices;
        if changed {
            self.mark_dirty();
        }
        if back {
            self.focus_selection(Selection::Message(mi));
        }
        if delete {
            self.request_action(Action::DeleteSignal(mi, si));
        }
    }

    fn detail_attribute(&mut self, ui: &mut egui::Ui, ai: usize) {
        let pal = self.palette();
        if ai >= self.db.attr_defs.len() {
            self.selection = Selection::Network;
            return;
        }
        let mut changed = false;
        let mut delete = false;
        let mut rename: Option<(String, String)> = None;
        {
            let d = &mut self.db.attr_defs[ai];
            ui.horizontal(|ui| {
                ui.label(RichText::new("属性定义").size(18.0).strong());
                ui.label(RichText::new(format!("#{}", ai + 1)).color(pal.dim));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ghost_button(ui, "删除属性定义", pal.err) {
                        delete = true;
                    }
                });
            });
            ui.add_space(6.0);
            egui::Grid::new(("attr_form", ai))
                .num_columns(2)
                .spacing([10.0, 8.0])
                .show(ui, |ui| {
                    ui.label("名称");
                    let old = d.name.clone();
                    if ui
                        .add(egui::TextEdit::singleline(&mut d.name).desired_width(260.0))
                        .changed()
                    {
                        changed = true;
                        if !old.is_empty() && !d.name.is_empty() && old != d.name {
                            rename = Some((old, d.name.clone()));
                        }
                    }
                    ui.end_row();

                    ui.label("作用域");
                    let scopes = [("", "网络"), ("BO_", "报文 BO_"), ("SG_", "信号 SG_"), ("BU_", "节点 BU_")];
                    let cur = scopes
                        .iter()
                        .find(|(k, _)| *k == d.object)
                        .map(|(_, l)| *l)
                        .unwrap_or("网络");
                    egui::ComboBox::from_id_salt(("attr_scope", ai))
                        .selected_text(cur)
                        .width(160.0)
                        .show_ui(ui, |ui| {
                            for (k, label) in scopes {
                                if ui.selectable_label(d.object == k, label).clicked() && d.object != k {
                                    d.object = k.to_string();
                                    changed = true;
                                }
                            }
                        });
                    ui.end_row();

                    ui.label("数据类型");
                    let types = ["STRING", "INT", "HEX", "FLOAT", "ENUM"];
                    egui::ComboBox::from_id_salt(("attr_type", ai))
                        .selected_text(&d.value_type)
                        .width(160.0)
                        .show_ui(ui, |ui| {
                            for t in types {
                                if ui.selectable_label(d.value_type == t, t).clicked() && d.value_type != t {
                                    d.value_type = t.to_string();
                                    changed = true;
                                }
                            }
                        });
                    ui.end_row();

                    if matches!(d.value_type.as_str(), "INT" | "HEX" | "FLOAT") {
                        ui.label("最小/最大值");
                        ui.horizontal(|ui| {
                            if ui
                                .add(egui::TextEdit::singleline(&mut d.min).desired_width(80.0))
                                .changed()
                            {
                                changed = true;
                            }
                            ui.label("..");
                            if ui
                                .add(egui::TextEdit::singleline(&mut d.max).desired_width(80.0))
                                .changed()
                            {
                                changed = true;
                            }
                        });
                        ui.end_row();
                    }
                    if d.value_type == "ENUM" {
                        ui.label("枚举值");
                        ui.vertical(|ui| {
                            let mut remove_ev: Option<usize> = None;
                            for (ei, ev) in d.enum_values.iter_mut().enumerate() {
                                ui.push_id(("enum_row", ai, ei), |ui| {
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add(egui::TextEdit::singleline(ev).desired_width(200.0))
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                        if ghost_button(ui, "×", pal.dim) {
                                            remove_ev = Some(ei);
                                        }
                                    });
                                });
                            }
                            if let Some(ei) = remove_ev {
                                d.enum_values.remove(ei);
                                changed = true;
                            }
                            if ghost_button(ui, "＋ 添加枚举值", pal.accent) {
                                d.enum_values.push(format!("Value{}", d.enum_values.len()));
                                changed = true;
                            }
                        });
                        ui.end_row();
                    }

                    ui.label("默认值");
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut d.has_default, "有默认值").changed() {
                            changed = true;
                        }
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut d.default)
                                    .hint_text("BA_DEF_DEF_")
                                    .desired_width(160.0),
                            )
                            .changed()
                        {
                            changed = true;
                        }
                        if ui.checkbox(&mut d.default_quoted, "带引号").changed() {
                            changed = true;
                        }
                    });
                    ui.end_row();
                });
        }
        if let Some((old, new)) = rename {
            let update = |attrs: &mut Vec<AttrVal>| {
                for a in attrs.iter_mut() {
                    if a.name == old {
                        a.name = new.clone();
                    }
                }
            };
            update(&mut self.db.network_attrs);
            for n in &mut self.db.nodes {
                update(&mut n.attrs);
            }
            for m in &mut self.db.messages {
                update(&mut m.attrs);
                for s in &mut m.signals {
                    update(&mut s.attrs);
                }
            }
        }
        if changed {
            self.mark_dirty();
        }
        if delete {
            self.request_action(Action::DeleteAttrDef(ai));
        }
    }

    fn detail_value_table(&mut self, ui: &mut egui::Ui, ti: usize) {
        let pal = self.palette();
        if ti >= self.db.value_tables.len() {
            self.selection = Selection::Network;
            return;
        }
        let mut changed = false;
        let mut delete = false;
        {
            let vt = &mut self.db.value_tables[ti];
            ui.horizontal(|ui| {
                ui.label(RichText::new("值表 (VAL_TABLE_)").size(18.0).strong());
                ui.label(RichText::new(format!("#{}", ti + 1)).color(pal.dim));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ghost_button(ui, "删除值表", pal.err) {
                        delete = true;
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("名称");
                if ui
                    .add(egui::TextEdit::singleline(&mut vt.name).desired_width(260.0))
                    .changed()
                {
                    changed = true;
                }
            });
            ui.add_space(6.0);
            let mut remove_row: Option<usize> = None;
            for (vi, (k, desc)) in vt.entries.iter_mut().enumerate() {
                ui.push_id(("vtdef_row", ti, vi), |ui| {
                    ui.horizontal(|ui| {
                        if ui.add(egui::DragValue::new(k).speed(1.0)).changed() {
                            changed = true;
                        }
                        if ui
                            .add(
                                egui::TextEdit::singleline(desc)
                                    .hint_text("描述")
                                    .desired_width(300.0),
                            )
                            .changed()
                        {
                            changed = true;
                        }
                        if ghost_button(ui, "×", pal.dim) {
                            remove_row = Some(vi);
                        }
                    });
                });
            }
            if let Some(vi) = remove_row {
                vt.entries.remove(vi);
                changed = true;
            }
            if ghost_button(ui, "＋ 添加值", pal.accent) {
                let next = unique_vt_entry(vt);
                vt.entries.push((next, String::new()));
                changed = true;
            }
        }
        if changed {
            self.mark_dirty();
        }
        if delete {
            self.request_action(Action::DeleteValueTable(ti));
        }
    }

    fn show_palette(&mut self, ctx: &egui::Context) {
        let pal = self.palette();
        if self.items_dirty && !self.palette_open {
            // no-op; items rebuilt when palette opens
        }
        let win = egui::Window::new("palette")
            .id(egui::Id::new("command_palette"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_TOP, [0.0, 76.0])
            .min_width(700.0)
            .max_width(700.0)
            .frame(
                egui::Frame::new()
                    .fill(pal.card)
                    .stroke(Stroke::new(1.0, pal.accent))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(12)),
            );
        let mut picked: Option<usize> = None;
        let mut close = false;
        let resp = win.show(ctx, |ui| {
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(egui::vec2(20.0, 22.0), Sense::hover());
                let ip = ui.painter_at(ir);
                let c = ir.center() - egui::vec2(1.5, 1.5);
                ip.circle_stroke(c, 5.0, Stroke::new(1.8, pal.accent));
                ip.line_segment(
                    [c + egui::vec2(3.4, 3.4), c + egui::vec2(7.4, 7.4)],
                    Stroke::new(1.8, pal.accent),
                );
                let te = ui.add(
                    egui::TextEdit::singleline(&mut self.palette_query)
                        .hint_text("全局模糊搜索：报文/信号/节点/属性  (m: s: n: a: 前缀，支持 EngSpd→Engine_Speed)")
                        .desired_width(f32::INFINITY)
                        .font(FontId::proportional(15.0)),
                );
                if self.palette_focus {
                    te.request_focus();
                    self.palette_focus = false;
                }
                if te.changed() {
                    self.palette_sel = 0;
                    self.update_palette_results();
                }
            });
            ui.add_space(6.0);
            ui.separator();
            let down = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown));
            let up = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp));
            let enter = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
            let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
            if esc {
                close = true;
            }
            if !self.palette_results.is_empty() {
                if down {
                    self.palette_sel = (self.palette_sel + 1) % self.palette_results.len();
                }
                if up {
                    self.palette_sel = if self.palette_sel == 0 {
                        self.palette_results.len() - 1
                    } else {
                        self.palette_sel - 1
                    };
                }
                if enter {
                    picked = self.palette_results.get(self.palette_sel).copied();
                }
            } else if enter {
                close = true;
            }
            let results = self.palette_results.clone();
            if results.is_empty() {
                ui.add_space(10.0);
                if self.palette_query.trim().is_empty() {
                    ui.label(
                        RichText::new("输入关键词开始搜索。")
                            .color(pal.text)
                            .size(14.0)
                            .strong(),
                    );
                    ui.add_space(4.0);
                    for line in [
                        "• 模糊匹配：EngSpd → Engine_Speed，WhlSpd → Wheel_Speed（子序列 / 编辑距离容错）",
                        "• 类型前缀：m: 报文   s: 信号   n: 节点   a: 属性定义",
                        "• 上下文搜索：单位（km/h）、值表描述、节点注释、发送者/接收者",
                        "• ↑↓ 选择结果，Enter 或点击跳转，Esc 关闭",
                    ] {
                        ui.label(RichText::new(line).color(pal.dim).size(12.5));
                    }
                    ui.add_space(6.0);
                } else {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!("没有找到与 \"{}\" 匹配的对象", self.palette_query))
                            .color(pal.dim),
                    );
                    ui.add_space(8.0);
                }
            } else {
                for (ri, &item_idx) in results.iter().enumerate() {
                    let Some(it) = self.items.get(item_idx) else {
                        continue;
                    };
                    if ri >= 12 {
                        break;
                    }
                    let selected = ri == self.palette_sel;
                    let (rect, cell) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 44.0),
                        Sense::click(),
                    );
                    let p = ui.painter_at(rect);
                    if selected {
                        p.rect_filled(rect, CornerRadius::same(6), pal.sel);
                    } else if cell.hovered() {
                        p.rect_filled(rect, CornerRadius::same(6), pal.hover);
                    }
                    let badge_col = kind_color(it.kind);
                    let badge_rect = egui::Rect::from_min_size(
                        egui::pos2(rect.left() + 8.0, rect.center().y - 10.0),
                        egui::vec2(38.0, 20.0),
                    );
                    p.rect_filled(badge_rect, CornerRadius::same(4), badge_col);
                    p.text(
                        badge_rect.center(),
                        Align2::CENTER_CENTER,
                        it.kind.label(),
                        FontId::proportional(11.0),
                        Color32::WHITE,
                    );
                    let name_x = badge_rect.right() + 10.0;
                    let text_w = (rect.right() - name_x - 10.0).max(40.0);
                    let mut njob = egui::text::LayoutJob::simple_singleline(
                        it.name.clone(),
                        FontId::proportional(14.0),
                        pal.text,
                    );
                    njob.wrap = egui::text::TextWrapping::truncate_at_width(text_w);
                    let ngalley = p.layout_job(njob);
                    let ngh = ngalley.size().y;
                    p.galley(
                        egui::pos2(name_x, rect.top() + 13.0 - ngh * 0.5),
                        ngalley,
                        pal.text,
                    );
                    if !it.context.is_empty() {
                        let mut cjob = egui::text::LayoutJob::simple_singleline(
                            it.context.clone(),
                            FontId::proportional(11.0),
                            pal.dim,
                        );
                        cjob.wrap = egui::text::TextWrapping::truncate_at_width(text_w);
                        let cgalley = p.layout_job(cjob);
                        let cgh = cgalley.size().y;
                        p.galley(
                            egui::pos2(name_x, rect.top() + 31.0 - cgh * 0.5),
                            cgalley,
                            pal.dim,
                        );
                    }
                    if cell.clicked() {
                        picked = Some(item_idx);
                    }
                    if cell.hovered() {
                        self.palette_sel = ri;
                    }
                }
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("↑↓ 选择 · Enter 打开 · Esc 关闭 · m:/s:/n:/a: 过滤")
                        .color(pal.dim)
                        .size(11.0),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let sigs: usize = self.items.iter().filter(|i| i.kind == search::Kind::Signal).count();
                    ui.label(
                        RichText::new(format!(
                            "{} 项 (信号 {}) · {:.1} ms",
                            self.items.len(),
                            sigs,
                            self.palette_ms
                        ))
                        .color(pal.dim)
                        .size(11.0),
                    );
                });
            });
        });
        if self.palette_guard {
            // the click that opened the palette must not close it in the same frame
            self.palette_guard = false;
        } else if let Some(resp) = resp {
            let rect = resp.response.rect;
            if ctx.input(|i| {
                i.pointer.any_click()
                    && i.pointer
                        .interact_pos()
                        .map_or(false, |p| !rect.contains(p))
            }) {
                close = true;
            }
        }
        if let Some(idx) = picked {
            self.jump_to_item(idx);
        } else if close {
            self.palette_open = false;
        }
    }

    fn show_validate_window(&mut self, ctx: &egui::Context) {
        let pal = self.palette();
        if self.issues_dirty {
            self.issues = validate::validate(&self.db);
            self.issues_dirty = false;
        }
        let mut open = self.validate_open;
        let mut jump: Option<Selection> = None;
        let mut recheck = false;
        egui::Window::new("一致性校验")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([820.0, 520.0])
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let errors = self.issues.iter().filter(|i| i.severity == validate::Severity::Error).count();
                    let warns = self.issues.len() - errors;
                    ui.label(
                        RichText::new(format!("错误 {errors} 条 · 警告 {warns} 条"))
                            .strong()
                            .color(if errors > 0 { pal.err } else if warns > 0 { pal.warn } else { pal.ok }),
                    );
                    ui.add_space(8.0);
                    if ui.button("重新校验").clicked() {
                        recheck = true;
                    }
                    ui.label(
                        RichText::new("检查项：波特率声明 · 名称长度≤32 · 节点引用 · ID 冲突 · DLC · CAN FD 长度 · 周期属性 · 信号越界/长度 · 位重叠 · 重名 · 值描述长度/取值")
                            .color(pal.dim)
                            .size(11.5),
                    );
                });
                ui.separator();
                if self.issues.is_empty() {
                    ui.add_space(20.0);
                    ui.label(
                        RichText::new("✓ 未发现一致性问题")
                            .size(16.0)
                            .strong()
                            .color(pal.ok),
                    );
                } else {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for issue in &self.issues {
                                let color = match issue.severity {
                                    validate::Severity::Error => pal.err,
                                    validate::Severity::Warning => pal.warn,
                                };
                                let text = format!("[{}] {}", issue.severity.label(), issue.text);
                                let resp = ui.selectable_label(false, RichText::new(text).color(color));
                                if resp.clicked() {
                                    if let Some(mi) = issue.message {
                                        if let Some(si) = issue.signal {
                                            jump = Some(Selection::Signal(mi, si));
                                        } else {
                                            jump = Some(Selection::Message(mi));
                                        }
                                    }
                                }
                            }
                        });
                }
            });
        self.validate_open = open;
        if recheck {
            self.open_validate();
        }
        if let Some(sel) = jump {
            self.focus_selection(sel);
            self.validate_open = false;
        }
    }

    fn show_diff_window(&mut self, ctx: &egui::Context) {
        let pal = self.palette();
        let mut open = self.diff_open;
        let mut pick_file: Option<PathBuf> = None;
        let mut recompute = false;
        egui::Window::new("DBC Diff 对比")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([860.0, 560.0])
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("A (当前):").strong());
                    ui.label(
                        RichText::new(if self.has_file() {
                            self.db.path.display().to_string()
                        } else {
                            format!("{}（未保存）", self.db.name)
                        })
                        .color(pal.dim),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("B (对比):").strong());
                    ui.add(
                        egui::TextEdit::singleline(&mut self.diff_path)
                            .hint_text("选择另一个 DBC 文件…")
                            .desired_width(460.0),
                    );
                    if ui.button("选择…").clicked() {
                        if let Some(p) = rfd::FileDialog::new()
                            .add_filter("DBC 文件", &["dbc"])
                            .pick_file()
                        {
                            pick_file = Some(p);
                        }
                    }
                    if ui.button("重新对比").clicked() {
                        recompute = true;
                    }
                });
                if !self.diff_error.is_empty() {
                    ui.label(RichText::new(&self.diff_error).color(pal.err));
                }
                if self.diff_loaded {
                    let added = self.diff_entries.iter().filter(|e| e.change == diff::Change::Added).count();
                    let removed = self.diff_entries.iter().filter(|e| e.change == diff::Change::Removed).count();
                    let modified = self.diff_entries.iter().filter(|e| e.change == diff::Change::Modified).count();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("差异 {} 处", self.diff_entries.len())).strong());
                        ui.label(RichText::new(format!("+ 新增 {added}")).color(pal.ok));
                        ui.label(RichText::new(format!("- 删除 {removed}")).color(pal.err));
                        ui.label(RichText::new(format!("~ 修改 {modified}")).color(pal.warn));
                        ui.separator();
                        ui.checkbox(&mut self.diff_show_added, "新增");
                        ui.checkbox(&mut self.diff_show_removed, "删除");
                        ui.checkbox(&mut self.diff_show_modified, "修改");
                    });
                }
                ui.separator();
                if !self.diff_loaded {
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("选择对比 DBC 文件后点击「重新对比」。当前 A 使用编辑器内正在编辑的内容（含未保存修改）。")
                            .color(pal.dim),
                    );
                } else if self.diff_entries.is_empty() {
                    ui.add_space(20.0);
                    ui.label(RichText::new("✓ 两个 DBC 结构完全一致").size(15.0).color(pal.ok));
                } else {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for e in &self.diff_entries {
                                let show = match e.change {
                                    diff::Change::Added => self.diff_show_added,
                                    diff::Change::Removed => self.diff_show_removed,
                                    diff::Change::Modified => self.diff_show_modified,
                                };
                                if !show {
                                    continue;
                                }
                                let color = match e.change {
                                    diff::Change::Added => pal.ok,
                                    diff::Change::Removed => pal.err,
                                    diff::Change::Modified => pal.warn,
                                };
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(e.change.label()).color(color).strong().size(12.0));
                                    ui.label(
                                        RichText::new(format!("[{}]", e.section))
                                            .color(pal.dim)
                                            .size(11.5),
                                    );
                                    ui.label(RichText::new(&e.name).strong());
                                });
                                if !e.detail.is_empty() {
                                    ui.label(RichText::new(&e.detail).color(pal.dim).size(12.0));
                                }
                                ui.separator();
                            }
                        });
                }
            });
        self.diff_open = open;
        if let Some(p) = pick_file {
            self.run_diff(p);
        } else if recompute {
            let p = self.diff_path.trim().to_string();
            if p.is_empty() {
                self.diff_error = "请先选择对比文件或输入路径".into();
            } else {
                self.run_diff(PathBuf::from(p));
            }
        }
    }

    fn show_new_signal_window(&mut self, ctx: &egui::Context) {
        let pal = self.palette();
        let Some(mut form) = self.new_signal.clone() else {
            return;
        };
        let msg_name = self
            .db
            .messages
            .get(form.message)
            .map(|m| m.name.clone())
            .unwrap_or_default();
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new("新增信号")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(RichText::new(format!("目标报文: {} (0x{:X})", msg_name, self.db.messages.get(form.message).map(|m| m.id).unwrap_or(0))).color(pal.dim));
                ui.add_space(6.0);
                egui::Grid::new("new_sig_form")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("名称");
                        ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(220.0));
                        ui.end_row();
                        ui.label("起始位 / 长度");
                        ui.horizontal(|ui| {
                            ui.add(egui::DragValue::new(&mut form.start_bit).range(0..=511).speed(1));
                            ui.label("|");
                            ui.add(egui::DragValue::new(&mut form.length).range(1..=64).speed(1));
                        });
                        ui.end_row();
                        ui.label("字节序 / 符号");
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_id_salt("new_sig_order")
                                .selected_text(if form.little_endian { "Intel" } else { "Motorola" })
                                .width(110.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut form.little_endian, true, "Intel");
                                    ui.selectable_value(&mut form.little_endian, false, "Motorola");
                                });
                            ui.checkbox(&mut form.signed, "有符号");
                        });
                        ui.end_row();
                        ui.label("Factor / Offset");
                        ui.horizontal(|ui| {
                            ui.add(egui::DragValue::new(&mut form.factor).speed(0.1));
                            ui.label(",");
                            ui.add(egui::DragValue::new(&mut form.offset).speed(0.1));
                        });
                        ui.end_row();
                        ui.label("Min / Max");
                        ui.horizontal(|ui| {
                            ui.add(egui::DragValue::new(&mut form.min).speed(1.0));
                            ui.label("..");
                            ui.add(egui::DragValue::new(&mut form.max).speed(1.0));
                        });
                        ui.end_row();
                        ui.label("单位");
                        ui.add(egui::TextEdit::singleline(&mut form.unit).desired_width(140.0));
                        ui.end_row();
                        ui.label("多路复用");
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_id_salt("new_sig_mux")
                                .selected_text(match form.mux_kind {
                                    0 => "无",
                                    1 => "M 复用器",
                                    2 => "mN 被复用",
                                    _ => "mNM 复用器+被复用",
                                })
                                .width(170.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut form.mux_kind, 0, "无");
                                    ui.selectable_value(&mut form.mux_kind, 1, "M 复用器");
                                    ui.selectable_value(&mut form.mux_kind, 2, "mN 被复用");
                                    ui.selectable_value(&mut form.mux_kind, 3, "mNM 复用器+被复用");
                                });
                            if form.mux_kind == 2 || form.mux_kind == 3 {
                                ui.label("m =");
                                ui.add(egui::DragValue::new(&mut form.mux_value).speed(1.0));
                            }
                        });
                        ui.end_row();
                        ui.label("接收方 (逗号分隔)");
                        ui.add(
                            egui::TextEdit::singleline(&mut form.receivers)
                                .hint_text("如 GW,BCM（可留空）")
                                .desired_width(220.0),
                        );
                        ui.end_row();
                    });
                if !form.error.is_empty() {
                    ui.label(RichText::new(&form.error).color(pal.err));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("创建").clicked() {
                        confirm = true;
                    }
                    if ui.button("取消").clicked() {
                        cancel = true;
                    }
                });
            });
        if confirm {
            let name = form.name.trim().to_string();
            let mut err = String::new();
            if name.is_empty() {
                err = "信号名称不能为空".into();
            } else if self
                .db
                .messages
                .get(form.message)
                .map(|m| m.signals.iter().any(|s| s.name == name))
                .unwrap_or(true)
            {
                err = format!("该报文内已存在信号 {name}");
            } else if form.length == 0 || form.length > 64 {
                err = "长度必须在 1..64".into();
            } else if form.start_bit > 511 {
                err = "起始位不能超过 511".into();
            }
            if !err.is_empty() {
                form.error = err;
                self.new_signal = Some(form);
                return;
            }
            let receivers: Vec<String> = form
                .receivers
                .split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
            let mux = match form.mux_kind {
                0 => MuxType::None,
                1 => MuxType::Multiplexor,
                2 => MuxType::Multiplexed(form.mux_value),
                _ => MuxType::MultiplexedAndMultiplexor(form.mux_value),
            };
            let mi = form.message;
            if let Some(m) = self.db.messages.get_mut(mi) {
                m.signals.push(Signal {
                    name,
                    start_bit: form.start_bit,
                    length: form.length,
                    little_endian: form.little_endian,
                    signed: form.signed,
                    factor: form.factor,
                    offset: form.offset,
                    min: form.min,
                    max: form.max,
                    unit: form.unit,
                    comment: String::new(),
                    value_table: Vec::new(),
                    mux,
                    receivers,
                    attrs: Vec::new(),
                });
            }
            let si = self.db.messages[mi].signals.len() - 1;
            let new_name = self.db.messages[mi].signals[si].name.clone();
            self.expanded.insert(mi);
            self.mark_dirty();
            self.focus_selection(Selection::Signal(mi, si));
            self.status = format!("已新增信号 {new_name}");
            self.status_err = false;
            self.new_signal = None;
        } else if cancel || !open {
            self.new_signal = None;
        } else {
            self.new_signal = Some(form);
        }
    }

    fn show_help_window(&mut self, ctx: &egui::Context) {
        let pal = self.palette();
        let mut open = self.help_open;
        egui::Window::new("快捷键与搜索说明")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                for line in [
                    "Ctrl+K / Ctrl+P  打开全局模糊搜索面板",
                    "Ctrl+S  保存    Ctrl+Shift+S  另存为",
                    "Ctrl+O  打开 DBC    Ctrl+N  新建 DBC",
                    "搜索前缀：m: 报文    s: 信号    n: 节点    a: 属性定义",
                    "模糊容错：EngSpd→Engine_Speed · WhlSpd→Wheel_Speed",
                    "上下文匹配：单位、值表描述、节点/报文/信号注释、接收方",
                    "面板内：↑↓ 选择结果，Enter 或点击跳转并同步右侧详情，Esc 关闭",
                    "左侧树：点击 ▸/▾ 展开/折叠报文；点击信号可编辑完整字段与位图联动",
                    "校验：DLC 越界、位重叠（多路复用分组感知）、ID 冲突、重名",
                    "Diff：当前内容 (A) 对比另一个 DBC 文件 (B)，按报文/信号/节点/属性/值表分组",
                ] {
                    ui.label(RichText::new(line).color(pal.text));
                }
            });
        self.help_open = open;
    }

    fn show_busload_window(&mut self, ctx: &egui::Context) {
        let pal = self.palette();
        let is_fd = self.db.is_fd_bus();
        let db_nom = self.db.nominal_bitrate();
        let db_data = self.db.data_bitrate();
        let has_override = self.busload_nom.is_some() || self.busload_data.is_some();
        let first = self.busload_focus;
        self.busload_focus = false;
        let mut open = true;
        let mut apply = false;
        let mut clear = false;
        let mut cancel = false;
        egui::Window::new("设置总线波特率")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(
                    RichText::new("DBC 未声明波特率，或需要按实际总线参数重算时，可手动填写后计算静态 Busload。")
                        .color(pal.text)
                        .size(12.0),
                );
                ui.label(
                    RichText::new("仅用于本次测算，不会写入 DBC 文件。")
                        .color(pal.dim)
                        .size(11.5),
                );
                ui.add_space(6.0);
                let declared = if is_fd {
                    format!(
                        "DBC 声明：总线类型 CAN FD · 标称 {} · 数据 {}",
                        db_nom
                            .map(busload::format_bitrate)
                            .unwrap_or_else(|| "未声明".into()),
                        db_data
                            .map(busload::format_bitrate)
                            .unwrap_or_else(|| "未声明".into()),
                    )
                } else {
                    format!(
                        "DBC 声明：总线类型 CAN · 标称 {}",
                        db_nom
                            .map(busload::format_bitrate)
                            .unwrap_or_else(|| "未声明".into()),
                    )
                };
                ui.label(RichText::new(declared).color(pal.dim).size(11.5));
                ui.add_space(4.0);
                egui::Grid::new("busload_rates_grid")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("标称波特率 (kbit/s)").color(pal.text));
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut self.busload_nom_text)
                                .desired_width(150.0)
                                .hint_text("如 500"),
                        );
                        if first {
                            r.request_focus();
                        }
                        ui.end_row();
                        if is_fd {
                            ui.label(RichText::new("数据波特率 (kbit/s)").color(pal.text));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.busload_data_text)
                                    .desired_width(150.0)
                                    .hint_text("如 2000"),
                            );
                            ui.end_row();
                        }
                    });
                ui.label(
                    RichText::new("可填 kbit/s 数值（如 500、2000），也支持 500 kbit/s、2 Mbit/s、500000 bit/s。")
                        .color(pal.dim)
                        .size(11.0),
                );
                if !self.busload_err.is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(&self.busload_err).color(pal.err).size(11.5));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(RichText::new("计算").strong()))
                        .clicked()
                    {
                        apply = true;
                    }
                    if has_override && ui.button("清除手动值").clicked() {
                        clear = true;
                    }
                    if ui.button("取消").clicked() {
                        cancel = true;
                    }
                });
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    apply = true;
                }
            });
        if apply {
            let mut new_nom: Option<u32> = None;
            let mut new_data: Option<u32> = None;
            let mut err: Option<String> = None;
            if self.busload_nom_text.trim().is_empty() {
                err = Some("请填写标称波特率（单位 kbit/s，如 500）".into());
            } else {
                match busload::parse_bitrate_input(&self.busload_nom_text) {
                    None => {
                        err = Some(
                            "标称波特率无效：请输入大于 0 的数值（单位 kbit/s，如 500）".into(),
                        )
                    }
                    Some(nom) => {
                        if is_fd {
                            if self.busload_data_text.trim().is_empty() {
                                err =
                                    Some("请填写 CAN FD 数据波特率（单位 kbit/s，如 2000）".into());
                            } else if let Some(d) = busload::parse_bitrate_input(&self.busload_data_text)
                            {
                                new_nom = Some(nom);
                                new_data = Some(d);
                            } else {
                                err = Some(
                                    "数据波特率无效：请输入大于 0 的数值（单位 kbit/s，如 2000）"
                                        .into(),
                                );
                            }
                        } else {
                            new_nom = Some(nom);
                        }
                    }
                }
            }
            if let Some(n) = new_nom {
                self.busload_nom = if db_nom == Some(n) { None } else { Some(n) };
                self.busload_data = if is_fd {
                    new_data.and_then(|d| if db_data == Some(d) { None } else { Some(d) })
                } else {
                    None
                };
                self.busload_open = false;
                self.busload_err.clear();
                self.status = if is_fd {
                    format!(
                        "静态 Busload 已按手动波特率计算：标称 {} / 数据 {}",
                        busload::format_bitrate(n),
                        busload::format_bitrate(new_data.unwrap_or(n))
                    )
                } else {
                    format!(
                        "静态 Busload 已按手动波特率计算：标称 {}",
                        busload::format_bitrate(n)
                    )
                };
                self.status_err = false;
            } else {
                self.busload_err = err.unwrap_or_default();
            }
        } else if clear {
            self.busload_nom = None;
            self.busload_data = None;
            self.busload_open = false;
            self.busload_err.clear();
            self.status = "已清除手动波特率，恢复 DBC 声明值".into();
            self.status_err = false;
        } else if cancel || !open {
            self.busload_open = false;
            self.busload_err.clear();
        }
    }

    fn show_confirm_window(&mut self, ctx: &egui::Context) {
        let Some(act) = self.confirm_action.clone() else {
            return;
        };
        let pal = self.palette();
        let mut open = true;
        let mut save_continue = false;
        let mut discard = false;
        let mut cancel = false;
        egui::Window::new("未保存修改")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(RichText::new("当前 DBC 有未保存的修改，是否保存？").color(pal.text));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("保存并继续").clicked() {
                        save_continue = true;
                    }
                    if ui.button("不保存").clicked() {
                        discard = true;
                    }
                    if ui.button("取消").clicked() {
                        cancel = true;
                    }
                });
            });
        if save_continue {
            if self.save(false) {
                self.confirm_action = None;
                self.handle_action(act);
            }
        } else if discard {
            self.confirm_action = None;
            self.dirty = false;
            self.handle_action(act);
        } else if cancel || !open {
            self.confirm_action = None;
        }
    }
}

impl eframe::App for EditorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // eframe 首帧渲染后才显示窗口；刚显示时 DWM 尚未合成，标题栏主题写入会丢失，启动后 1.5s 内按间隔补发
        let t = ctx.input(|i| i.time);
        self.theme_resend_frames = self.theme_resend_frames.saturating_add(1);
        let resend = self.theme_resend_frames <= 4
            || (t <= 1.5 && (self.theme_resend_t < 0.0 || t - self.theme_resend_t >= 0.25));
        if resend {
            self.theme_resend_t = t;
            let st = if self.theme == ThemeMode::Light {
                egui::SystemTheme::Light
            } else {
                egui::SystemTheme::Dark
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(st));
            if t <= 1.5 {
                ctx.request_repaint_after(std::time::Duration::from_millis(120));
            }
        }
        let sc = take_shortcuts(&ctx);
        if sc.palette {
            if self.palette_open {
                self.palette_focus = true;
            } else {
                self.open_palette();
            }
        }
        if sc.save_as {
            self.request_action(Action::SaveAs);
        } else if sc.save {
            self.request_action(Action::Save);
        }
        if sc.open {
            self.request_action(Action::OpenFile);
        }
        if sc.new {
            self.request_action(Action::NewFile);
        }
        let pal = self.palette();
        self.show_top(ui);
        self.show_status(ui);
        egui::Panel::left("editor_tree")
            .resizable(true)
            .default_size(330.0)
            .min_size(230.0)
            .max_size(620.0)
            .frame(
                egui::Frame::new()
                    .fill(pal.panel)
                    .inner_margin(Margin::symmetric(6, 6)),
            )
            .show(ui, |ui| {
                self.show_tree(ui);
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(pal.bg)
                    .inner_margin(Margin::same(14)),
            )
            .show(ui, |ui| {
                self.show_detail(ui);
            });
        if self.palette_open {
            self.show_palette(&ctx);
        }
        if self.validate_open {
            self.show_validate_window(&ctx);
        }
        if self.diff_open {
            self.show_diff_window(&ctx);
        }
        if self.new_signal.is_some() {
            self.show_new_signal_window(&ctx);
        }
        if self.help_open {
            self.show_help_window(&ctx);
        }
        if self.busload_open {
            self.show_busload_window(&ctx);
        }
        if self.confirm_action.is_some() {
            self.show_confirm_window(&ctx);
        }
        if sc.quit || self.quit_requested {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if let Some(p) = self.shot_path.clone() {
            self.shot_frames += 1;
            ctx.request_repaint();
            if self.shot_frames == 10 {
                let done = self.shot_done.clone();
                let ctx2 = ctx.clone();
                ctx.request_screenshot(move |img| {
                    let _ = write_bmp(&p, &img);
                    done.store(true, Ordering::SeqCst);
                    ctx2.request_repaint();
                });
            } else if self.shot_frames > 10 && self.shot_done.load(Ordering::SeqCst) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

struct Shortcuts {
    palette: bool,
    save: bool,
    save_as: bool,
    open: bool,
    new: bool,
    quit: bool,
}

fn take_shortcuts(ctx: &egui::Context) -> Shortcuts {
    let mut sc = Shortcuts {
        palette: false,
        save: false,
        save_as: false,
        open: false,
        new: false,
        quit: false,
    };
    ctx.input_mut(|i| {
        i.events.retain(|ev| {
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = ev
            {
                if modifiers.ctrl && !modifiers.alt {
                    match *key {
                        egui::Key::S => {
                            if modifiers.shift {
                                sc.save_as = true;
                            } else {
                                sc.save = true;
                            }
                            return false;
                        }
                        egui::Key::O => {
                            sc.open = true;
                            return false;
                        }
                        egui::Key::N => {
                            sc.new = true;
                            return false;
                        }
                        egui::Key::K | egui::Key::P | egui::Key::F => {
                            sc.palette = true;
                            return false;
                        }
                        _ => {}
                    }
                }
            }
            true
        });
    });
    sc
}

#[derive(Clone, Copy)]
enum ToolIcon {
    Open,
    Save,
    Check,
    Diff,
}

fn flat_menu_style(ui: &mut egui::Ui, pal: &Palette) {
    let v = ui.visuals_mut();
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.bg_stroke = Stroke::NONE;
        w.expansion = 0.0;
        w.corner_radius = CornerRadius::same(4);
    }
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text);
    v.widgets.hovered.weak_bg_fill = pal.hover;
    v.widgets.hovered.bg_fill = pal.hover;
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, pal.text);
    v.widgets.active.weak_bg_fill = pal.sel;
    v.widgets.active.bg_fill = pal.sel;
    v.widgets.active.fg_stroke = Stroke::new(1.0, pal.text);
    v.widgets.open.weak_bg_fill = pal.hover;
    v.widgets.open.bg_fill = pal.hover;
    v.widgets.open.fg_stroke = Stroke::new(1.0, pal.text);
    ui.style_mut().spacing.button_padding = egui::vec2(9.0, 4.0);
    ui.style_mut().spacing.item_spacing = egui::vec2(2.0, 4.0);
}

fn toolbar_button(ui: &mut egui::Ui, pal: &Palette, icon: ToolIcon, label: &str) -> egui::Response {
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(12.5), pal.text)
        .size()
        .x;
    let w = 14.0 + 6.0 + text_w + 20.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 26.0), Sense::click());
    let p = ui.painter_at(rect);
    if resp.is_pointer_button_down_on() {
        p.rect_filled(rect, CornerRadius::same(5), pal.sel);
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(5), pal.hover);
    }
    let fg = if resp.hovered() { pal.accent } else { pal.text };
    paint_tool_icon(&p, egui::pos2(rect.left() + 12.0, rect.center().y), icon, fg);
    p.text(
        egui::pos2(rect.left() + 24.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.5),
        fg,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn paint_tool_icon(p: &egui::Painter, c: egui::Pos2, icon: ToolIcon, color: Color32) {
    let s = Stroke::new(1.5, color);
    let pt = |dx: f32, dy: f32| egui::pos2(c.x + dx, c.y + dy);
    match icon {
        ToolIcon::Open => {
            let r = egui::Rect::from_min_max(pt(-6.0, -2.5), pt(6.0, 5.0));
            p.rect_stroke(r, CornerRadius::same(1), s, egui::StrokeKind::Middle);
            p.line_segment([pt(-6.0, -2.5), pt(-4.5, -5.0)], s);
            p.line_segment([pt(-4.5, -5.0), pt(-0.5, -5.0)], s);
            p.line_segment([pt(-0.5, -5.0), pt(1.0, -2.5)], s);
        }
        ToolIcon::Save => {
            let r = egui::Rect::from_min_max(pt(-5.5, -5.5), pt(5.5, 5.5));
            p.rect_stroke(r, CornerRadius::same(1), s, egui::StrokeKind::Middle);
            p.line_segment([pt(-2.5, -5.5), pt(-2.5, -2.0)], s);
            p.line_segment([pt(-2.5, -2.0), pt(2.5, -2.0)], s);
            p.line_segment([pt(2.5, -2.0), pt(2.5, -5.5)], s);
            let r2 = egui::Rect::from_min_max(pt(-2.5, 1.5), pt(2.5, 5.5));
            p.rect_stroke(r2, CornerRadius::same(0), s, egui::StrokeKind::Middle);
        }
        ToolIcon::Check => {
            p.circle_stroke(c, 5.8, s);
            p.line_segment([pt(-2.6, 0.2), pt(-0.6, 2.2)], s);
            p.line_segment([pt(-0.6, 2.2), pt(3.0, -2.2)], s);
        }
        ToolIcon::Diff => {
            p.line_segment([pt(-6.0, -2.8), pt(6.0, -2.8)], s);
            p.line_segment([pt(6.0, -2.8), pt(3.4, -4.8)], s);
            p.line_segment([pt(6.0, -2.8), pt(3.4, -0.8)], s);
            p.line_segment([pt(-6.0, 2.8), pt(6.0, 2.8)], s);
            p.line_segment([pt(-6.0, 2.8), pt(-3.4, 0.8)], s);
            p.line_segment([pt(-6.0, 2.8), pt(-3.4, 4.8)], s);
        }
    }
}

fn toolbar_sep(ui: &mut egui::Ui, pal: &Palette) {
    ui.add_space(5.0);
    let (r, _) = ui.allocate_exact_size(egui::vec2(1.0, 18.0), Sense::hover());
    ui.painter()
        .vline(r.center().x, r.y_range(), Stroke::new(1.0, pal.border));
    ui.add_space(5.0);
}

fn ghost_button(ui: &mut egui::Ui, label: &str, fg: Color32) -> bool {
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(12.5), fg)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(text_w + 18.0, 24.0), Sense::click());
    let p = ui.painter_at(rect);
    if resp.is_pointer_button_down_on() {
        p.rect_filled(rect, CornerRadius::same(5), with_alpha(fg, 40));
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(5), with_alpha(fg, 22));
    }
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.5),
        fg,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn section_heading(ui: &mut egui::Ui, pal: &Palette, title: &str, hint: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(egui::vec2(3.0, 14.0), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::same(2), pal.accent);
        ui.label(RichText::new(title).size(14.5).strong());
        if !hint.is_empty() {
            ui.label(RichText::new(hint).color(pal.dim).size(11.5));
        }
    });
}

fn tab_strip(ui: &mut egui::Ui, pal: &Palette, active: &mut u8, tabs: &[&str]) {
    let width = ui.available_width();
    let h = 34.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, h), Sense::hover());
    ui.painter()
        .hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, pal.border));
    let mut x = rect.left();
    for (i, label) in tabs.iter().enumerate() {
        let is_active = *active == i as u8;
        let text_w = ui
            .painter()
            .layout_no_wrap((*label).to_owned(), FontId::proportional(13.0), pal.text)
            .size()
            .x;
        let w = text_w + 28.0;
        let tab_rect = egui::Rect::from_min_size(egui::pos2(x, rect.top()), egui::vec2(w, h));
        let resp = ui.interact(tab_rect, ui.scope_id().with(("tab", i)), Sense::click());
        let p = ui.painter_at(rect);
        if !is_active && resp.hovered() {
            p.rect_filled(
                tab_rect.shrink2(egui::vec2(2.0, 4.0)),
                CornerRadius::same(5),
                pal.hover,
            );
        }
        let color = if is_active {
            pal.accent
        } else if resp.hovered() {
            pal.text
        } else {
            pal.dim
        };
        p.text(
            egui::pos2(tab_rect.center().x, tab_rect.center().y - 1.0),
            Align2::CENTER_CENTER,
            *label,
            FontId::proportional(13.0),
            color,
        );
        if is_active {
            p.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(tab_rect.left() + 10.0, rect.bottom() - 2.0),
                    egui::vec2(w - 20.0, 2.0),
                ),
                CornerRadius::same(1),
                pal.accent,
            );
        }
        if resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            *active = i as u8;
        }
        x += w;
    }
}

fn flat_cell_style(ui: &mut egui::Ui, pal: &Palette) {
    let v = ui.visuals_mut();
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.bg_stroke = Stroke::NONE;
        w.expansion = 0.0;
        w.corner_radius = CornerRadius::same(5);
        w.fg_stroke = Stroke::new(1.0, pal.text);
    }
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    v.widgets.hovered.weak_bg_fill = with_alpha(pal.accent, 24);
    v.widgets.hovered.bg_fill = with_alpha(pal.accent, 24);
    v.widgets.active.weak_bg_fill = pal.sel;
    v.widgets.active.bg_fill = pal.sel;
    v.widgets.open.weak_bg_fill = pal.sel;
    v.widgets.open.bg_fill = pal.sel;
    v.table = egui::style::TableStyle {
        striped: false,
        stripe_fill: None,
        header_fill: pal.faint,
        header_stroke: Stroke::new(1.0, pal.border),
        row_stroke: Stroke::new(1.0, with_alpha(pal.border, 110)),
        column_stroke: Stroke::NONE,
        resize_stroke: Some(Stroke::new(1.0, with_alpha(pal.border, 140))),
        hovered_row_fill: Some(with_alpha(pal.accent, 14)),
        selected_row_fill: Some(pal.sel),
        outer_stroke: Stroke::NONE,
        corner_radius: CornerRadius::ZERO,
        cell_margin: Margin::symmetric(4, 2),
    };
    ui.style_mut().spacing.button_padding = egui::vec2(3.0, 1.0);
    ui.style_mut().spacing.item_spacing = egui::vec2(2.0, 2.0);
    ui.style_mut().spacing.interact_size.y = 18.0;
}

fn flat_text_cell(ui: &mut egui::Ui, pal: &Palette, text: &mut String) -> bool {
    let cell_rect = ui.max_rect().shrink2(egui::vec2(1.0, 1.0));
    let painter = ui.painter().clone();
    let bg = painter.add(egui::Shape::Noop);
    let frame = egui::Frame::new()
        .fill(Color32::TRANSPARENT)
        .inner_margin(Margin::symmetric(3, 1));
    let resp = ui.add(
        egui::TextEdit::singleline(text)
            .frame(frame)
            .desired_width(ui.available_width()),
    );
    if resp.has_focus() {
        painter.set(
            bg,
            egui::epaint::RectShape::new(
                cell_rect,
                CornerRadius::same(4),
                pal.card,
                Stroke::new(1.0, pal.accent),
                egui::StrokeKind::Inside,
            ),
        );
    } else if resp.hovered() {
        painter.set(
            bg,
            egui::epaint::RectShape::new(
                cell_rect,
                CornerRadius::same(4),
                with_alpha(pal.accent, 22),
                Stroke::NONE,
                egui::StrokeKind::Inside,
            ),
        );
    }
    resp.changed()
}

#[derive(Clone, Copy)]
enum TreeToggle {
    Root,
    Section(Section),
    Node(usize),
    Tx(usize),
    Rx(usize),
    Orphan,
    Msg(usize),
}

fn toggle_set(set: &mut HashSet<usize>, v: usize) {
    if !set.remove(&v) {
        set.insert(v);
    }
}

fn node_tx_list(db: &Database, ni: usize) -> Vec<usize> {
    let Some(n) = db.nodes.get(ni) else {
        return Vec::new();
    };
    db.messages
        .iter()
        .enumerate()
        .filter(|(_, m)| m.sender == n.name)
        .map(|(i, _)| i)
        .collect()
}

fn node_rx_list(db: &Database, ni: usize) -> Vec<usize> {
    let Some(n) = db.nodes.get(ni) else {
        return Vec::new();
    };
    db.messages
        .iter()
        .enumerate()
        .filter(|(_, m)| {
            m.signals
                .iter()
                .any(|s| s.receivers.iter().any(|r| r == &n.name))
        })
        .map(|(i, _)| i)
        .collect()
}

fn orphan_msg_list(db: &Database) -> Vec<usize> {
    db.messages
        .iter()
        .enumerate()
        .filter(|(_, m)| !db.nodes.iter().any(|n| n.name == m.sender))
        .map(|(i, _)| i)
        .collect()
}

fn msg_in_node_group(db: &Database, mi: usize) -> bool {
    db.messages
        .get(mi)
        .map_or(false, |m| db.nodes.iter().any(|n| n.name == m.sender))
}

fn push_msg_rows(rows: &mut Vec<TreeRow>, db: &Database, expanded: &HashSet<usize>, mi: usize) {
    rows.push(TreeRow::Message(mi));
    if expanded.contains(&mi) {
        if let Some(m) = db.messages.get(mi) {
            for si in 0..m.signals.len() {
                rows.push(TreeRow::Signal(mi, si));
            }
        }
    }
}

fn paint_pm_box(
    painter: &egui::Painter,
    center: egui::Pos2,
    expanded: bool,
    color: Color32,
) -> egui::Rect {
    let r = egui::Rect::from_center_size(center, egui::vec2(11.0, 11.0));
    painter.rect_stroke(
        r,
        CornerRadius::same(2),
        Stroke::new(1.2, color),
        egui::StrokeKind::Middle,
    );
    let s = Stroke::new(1.3, color);
    painter.line_segment(
        [
            egui::pos2(center.x - 3.0, center.y),
            egui::pos2(center.x + 3.0, center.y),
        ],
        s,
    );
    if !expanded {
        painter.line_segment(
            [
                egui::pos2(center.x, center.y - 3.0),
                egui::pos2(center.x, center.y + 3.0),
            ],
            s,
        );
    }
    r.expand(3.0)
}

fn parse_id_text(s: &str) -> Option<u32> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let v = if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u32::from_str_radix(h, 16).ok()?
    } else {
        t.parse::<u32>().ok()?
    };
    if v > 0x1FFF_FFFF {
        None
    } else {
        Some(v)
    }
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

fn attr_default_value(def: &AttrDef) -> AttrVal {
    let (value, quoted) = if def.has_default {
        (def.default.clone(), def.default_quoted || def.value_type == "STRING")
    } else {
        match def.value_type.as_str() {
            "STRING" => (String::new(), true),
            "ENUM" => (def.enum_values.first().cloned().unwrap_or_else(|| "0".into()), false),
            "FLOAT" => ("0".into(), false),
            _ => ("0".into(), false),
        }
    };
    AttrVal {
        name: def.name.clone(),
        value,
        quoted,
    }
}

fn attr_editor_ui(
    ui: &mut egui::Ui,
    pal: &Palette,
    attrs: &mut Vec<AttrVal>,
    defs: &[AttrDef],
    scope: &str,
    key: &str,
    choices: &mut HashMap<String, String>,
    changed: &mut bool,
) {
    let mut remove_idx: Option<usize> = None;
    for (ai, a) in attrs.iter_mut().enumerate() {
        let def = defs.iter().find(|d| d.name == a.name);
        ui.push_id((key, "attr", ai), |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&a.name).strong().size(12.5));
                let vtype = def.map(|d| d.value_type.as_str()).unwrap_or("STRING");
                match vtype {
                    "ENUM" => {
                        if let Some(d) = def {
                            let cur = a.value.clone();
                            let mut val = cur.clone();
                            egui::ComboBox::from_id_salt((key, "enum_val", ai))
                                .selected_text(val.clone())
                                .width(160.0)
                                .show_ui(ui, |ui| {
                                    for ev in &d.enum_values {
                                        ui.selectable_value(&mut val, ev.clone(), ev);
                                    }
                                });
                            if val != cur {
                                a.value = val;
                                *changed = true;
                            }
                        } else if ui
                            .add(egui::TextEdit::singleline(&mut a.value).desired_width(160.0))
                            .changed()
                        {
                            *changed = true;
                        }
                    }
                    _ => {
                        if ui
                            .add(egui::TextEdit::singleline(&mut a.value).desired_width(180.0))
                            .changed()
                        {
                            *changed = true;
                        }
                    }
                }
                if let Some(d) = def {
                    ui.label(RichText::new(&d.value_type).color(pal.dim).size(10.5));
                }
                if ghost_button(ui, "×", pal.dim) {
                    remove_idx = Some(ai);
                }
            });
        });
    }
    if let Some(ai) = remove_idx {
        attrs.remove(ai);
        *changed = true;
    }
    let avail: Vec<&AttrDef> = defs
        .iter()
        .filter(|d| d.object == scope && !attrs.iter().any(|a| a.name == d.name))
        .collect();
    if avail.is_empty() {
        if attrs.is_empty() {
            ui.label(RichText::new("（暂无可用属性定义）").color(pal.dim).size(11.5));
        }
        return;
    }
    let mut cur = choices.get(key).cloned().unwrap_or_default();
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt((key, "add_attr_combo"))
            .selected_text(if cur.is_empty() {
                "选择属性定义…".to_string()
            } else {
                cur.clone()
            })
            .width(170.0)
            .show_ui(ui, |ui| {
                for d in &avail {
                    if ui.selectable_label(cur == d.name, &d.name).clicked() {
                        cur = d.name.clone();
                    }
                }
            });
        choices.insert(key.to_string(), cur.clone());
        if ghost_button(ui, "＋ 添加属性", pal.accent) && !cur.is_empty() {
            if let Some(d) = defs.iter().find(|d| d.name == cur) {
                attrs.push(attr_default_value(d));
                *changed = true;
                choices.remove(key);
            }
        }
    });
}

fn receivers_editor(
    ui: &mut egui::Ui,
    pal: &Palette,
    receivers: &mut Vec<String>,
    nodes: &[String],
    key: &str,
    changed: &mut bool,
) {
    let mut remove_idx: Option<usize> = None;
    ui.horizontal_wrapped(|ui| {
        for (ri, r) in receivers.iter().enumerate() {
            if ghost_button(ui, &format!("{r} ×"), pal.text) {
                remove_idx = Some(ri);
            }
        }
        if nodes.is_empty() {
            ui.label(RichText::new("（无节点）").color(pal.dim).size(11.5));
        } else {
            let mut picked: Option<String> = None;
            egui::ComboBox::from_id_salt((key, "add_recv"))
                .selected_text("＋ 添加接收方")
                .width(140.0)
                .show_ui(ui, |ui| {
                    for n in nodes {
                        if !receivers.contains(n) && ui.selectable_label(false, n).clicked() {
                            picked = Some(n.clone());
                        }
                    }
                });
            if let Some(n) = picked {
                receivers.push(n);
                *changed = true;
            }
        }
    });
    if let Some(ri) = remove_idx {
        receivers.remove(ri);
        *changed = true;
    }
}

struct SigTableOutcome {
    changed: bool,
    open_signal: Option<(usize, usize)>,
    open_message: Option<usize>,
}

fn sig_mux_text(m: &MuxType) -> String {
    match m {
        MuxType::None => "-".into(),
        MuxType::Multiplexor => "M".into(),
        MuxType::Multiplexed(v) => format!("m{v}"),
        MuxType::MultiplexedAndMultiplexor(v) => format!("m{v}M"),
    }
}

fn sig_init_value(s: &Signal) -> f64 {
    s.attrs
        .iter()
        .find(|a| a.name == "GenSigStartValue")
        .and_then(|a| a.value.trim().parse::<f64>().ok())
        .unwrap_or(0.0)
}

fn set_sig_init_value(s: &mut Signal, v: f64) {
    let txt = fmt_f(v);
    if let Some(a) = s.attrs.iter_mut().find(|a| a.name == "GenSigStartValue") {
        a.value = txt;
        a.quoted = false;
    } else {
        s.attrs.push(AttrVal {
            name: "GenSigStartValue".into(),
            value: txt,
            quoted: false,
        });
    }
}

fn mix_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| -> u8 {
        (x as f32 + (y as f32 - x as f32) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

fn editable_signal_table(
    ui: &mut egui::Ui,
    pal: &Palette,
    db: &mut Database,
    rows: &[(usize, usize)],
    show_msg_col: bool,
    sel: Option<(usize, usize)>,
    max_h: f32,
) -> SigTableOutcome {
    let w_msg = if show_msg_col { 104.0 } else { 0.0 };
    let min_width = if show_msg_col { 1060.0 } else { 1034.0 };
    let widths: [f32; 13] = [
        140.0, 78.0, 40.0, 38.0, 88.0, 86.0, 40.0, 40.0, 40.0, 40.0, 42.0, 38.0, 40.0,
    ];
    let inner = egui::ScrollArea::horizontal()
        .id_salt(("sig_tbl_h", show_msg_col))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            flat_cell_style(ui, pal);
            ui.set_min_width(min_width);
            let mut changed = false;
            let mut open_signal: Option<(usize, usize)> = None;
            let mut open_message: Option<usize> = None;
            let mut table = TableBuilder::new(ui)
                .id_salt(("sig_tbl", show_msg_col))
                .resizable(true)
                .sense(Sense::click())
                .cell_layout(Layout::left_to_right(Align::Center))
                .max_scroll_height(max_h);
            if show_msg_col {
                table = table.column(Column::initial(w_msg).at_least(84.0).clip(true));
            }
            for w in widths {
                table = table.column(Column::initial(w).at_least((w - 6.0).max(30.0)).clip(true));
            }
            table = table.column(Column::remainder().at_least(90.0).clip(true));
            table
                .header(28.0, |mut header| {
                    let mut hcol = |text: &str| {
                        header.col(|ui| {
                            ui.label(RichText::new(text).strong().color(pal.dim).size(11.5));
                        });
                    };
                    if show_msg_col {
                        hcol("报文");
                    }
                    for t in [
                        "名称",
                        "Multiplexing",
                        "起始位",
                        "长度",
                        "字节序",
                        "值类型",
                        "初始值",
                        "Factor",
                        "Offset",
                        "Min",
                        "Max",
                        "单位",
                        "值表",
                        "注释",
                    ] {
                        hcol(t);
                    }
                })
                .body(|body| {
                    body.rows(28.0, rows.len(), |mut row| {
                        let idx = row.index();
                        let Some(&(mi, si)) = rows.get(idx) else {
                            return;
                        };
                        if mi >= db.messages.len() || si >= db.messages[mi].signals.len() {
                            return;
                        }
                        let selected = sel == Some((mi, si));
                        row.set_selected(selected);
                        if show_msg_col {
                            row.col(|ui| {
                                let mname = db.messages[mi].name.clone();
                                let r = ui.add(
                                    egui::Label::new(
                                        RichText::new(mname).color(pal.accent).size(12.0),
                                    )
                                    .sense(Sense::click()),
                                );
                                if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    open_message = Some(mi);
                                }
                            });
                        }
                        row.col(|ui| {
                            let name = db.messages[mi].signals[si].name.clone();
                            let r = ui.add(
                                egui::Label::new(
                                    RichText::new(name).color(pal.accent).size(12.5),
                                )
                                .sense(Sense::click()),
                            );
                            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                open_signal = Some((mi, si));
                            }
                        });
                        row.col(|ui| {
                            let s = &mut db.messages[mi].signals[si];
                            let cur = sig_mux_text(&s.mux);
                            egui::ComboBox::from_id_salt(("tbl_mux", mi, si))
                                .selected_text(cur)
                                .width(ui.available_width())
                                .show_ui(ui, |ui| {
                                    if ui
                                        .selectable_label(
                                            matches!(s.mux, MuxType::None),
                                            "- 无",
                                        )
                                        .clicked()
                                        && !matches!(s.mux, MuxType::None)
                                    {
                                        s.mux = MuxType::None;
                                        changed = true;
                                    }
                                    if ui
                                        .selectable_label(
                                            matches!(s.mux, MuxType::Multiplexor),
                                            "M 复用器",
                                        )
                                        .clicked()
                                        && !matches!(s.mux, MuxType::Multiplexor)
                                    {
                                        s.mux = MuxType::Multiplexor;
                                        changed = true;
                                    }
                                    for v in 0..8u64 {
                                        let is_cur = matches!(s.mux, MuxType::Multiplexed(x) if x == v);
                                        if ui.selectable_label(is_cur, format!("m{v} 被复用")).clicked()
                                            && !is_cur
                                        {
                                            s.mux = MuxType::Multiplexed(v);
                                            changed = true;
                                        }
                                    }
                                    if let MuxType::MultiplexedAndMultiplexor(v) = s.mux {
                                        ui.label(RichText::new(format!("当前 m{v}M")).color(pal.dim));
                                    }
                                });
                        });
                        row.col(|ui| {
                            let s = &mut db.messages[mi].signals[si];
                            if ui
                                .add(egui::DragValue::new(&mut s.start_bit).speed(1))
                                .changed()
                            {
                                changed = true;
                            }
                        });
                        row.col(|ui| {
                            let s = &mut db.messages[mi].signals[si];
                            if ui
                                .add(egui::DragValue::new(&mut s.length).speed(1))
                                .changed()
                            {
                                changed = true;
                            }
                        });
                        row.col(|ui| {
                            let s = &mut db.messages[mi].signals[si];
                            let mut le = s.little_endian;
                            egui::ComboBox::from_id_salt(("tbl_bo", mi, si))
                                .selected_text(if le { "Intel" } else { "Motorola" })
                                .width(ui.available_width())
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut le, true, "Intel (Little)");
                                    ui.selectable_value(&mut le, false, "Motorola (Big)");
                                });
                            if le != s.little_endian {
                                s.little_endian = le;
                                changed = true;
                            }
                        });
                        row.col(|ui| {
                            let s = &mut db.messages[mi].signals[si];
                            let mut signed = s.signed;
                            egui::ComboBox::from_id_salt(("tbl_sign", mi, si))
                                .selected_text(if signed { "Signed" } else { "Unsigned" })
                                .width(ui.available_width())
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut signed, false, "Unsigned");
                                    ui.selectable_value(&mut signed, true, "Signed");
                                });
                            if signed != s.signed {
                                s.signed = signed;
                                changed = true;
                            }
                        });
                        row.col(|ui| {
                            let s = &mut db.messages[mi].signals[si];
                            let mut init = sig_init_value(s);
                            if ui
                                .add(egui::DragValue::new(&mut init).speed(1.0))
                                .changed()
                            {
                                set_sig_init_value(s, init);
                                changed = true;
                            }
                        });
                        row.col(|ui| {
                            let s = &mut db.messages[mi].signals[si];
                            if ui
                                .add(egui::DragValue::new(&mut s.factor).speed(0.1))
                                .changed()
                            {
                                changed = true;
                            }
                        });
                        row.col(|ui| {
                            let s = &mut db.messages[mi].signals[si];
                            if ui
                                .add(egui::DragValue::new(&mut s.offset).speed(0.1))
                                .changed()
                            {
                                changed = true;
                            }
                        });
                        row.col(|ui| {
                            let s = &mut db.messages[mi].signals[si];
                            if ui
                                .add(egui::DragValue::new(&mut s.min).speed(1.0))
                                .changed()
                            {
                                changed = true;
                            }
                        });
                        row.col(|ui| {
                            let s = &mut db.messages[mi].signals[si];
                            if ui
                                .add(egui::DragValue::new(&mut s.max).speed(1.0))
                                .changed()
                            {
                                changed = true;
                            }
                        });
                        row.col(|ui| {
                            let s = &mut db.messages[mi].signals[si];
                            if flat_text_cell(ui, pal, &mut s.unit) {
                                changed = true;
                            }
                        });
                        row.col(|ui| {
                            let s = &db.messages[mi].signals[si];
                            if s.value_table.is_empty() {
                                ui.label(RichText::new("<none>").color(pal.dim).size(11.5));
                            } else {
                                let hover: Vec<String> = s
                                    .value_table
                                    .iter()
                                    .map(|(k, d)| format!("{k}={d}"))
                                    .collect();
                                ui.label(
                                    RichText::new(format!("{} 项", s.value_table.len()))
                                        .color(pal.accent)
                                        .size(11.5),
                                )
                                .on_hover_text(hover.join("\n"));
                            }
                        });
                        row.col(|ui| {
                            let s = &mut db.messages[mi].signals[si];
                            if flat_text_cell(ui, pal, &mut s.comment) {
                                changed = true;
                            }
                        });
                    });
                });
            SigTableOutcome {
                changed,
                open_signal,
                open_message,
            }
        });
    inner.inner
}

fn draw_signal_layout(
    ui: &mut egui::Ui,
    pal: &Palette,
    msg: &Message,
    sel: Option<usize>,
    max_h: f32,
) -> Option<usize> {
    let max_used_bit = msg
        .signals
        .iter()
        .flat_map(|s| signal_bit_positions(s))
        .max()
        .map(|m| m as usize + 1)
        .unwrap_or(0);
    let mut bytes_shown = (msg.dlc as usize).max(8);
    if max_used_bit > bytes_shown * 8 {
        bytes_shown = (max_used_bit + 7) / 8;
    }
    let bytes_shown = bytes_shown.clamp(1, 64);
    let total_bits = bytes_shown * 8;
    let frame_bits = msg.dlc as usize * 8;
    let mut owners: Vec<Vec<usize>> = vec![Vec::new(); total_bits];
    for (si, s) in msg.signals.iter().enumerate() {
        for p in signal_bit_positions(s) {
            let pu = p as usize;
            if pu < total_bits && !owners[pu].contains(&si) {
                owners[pu].push(si);
            }
        }
    }
    let cols = 8usize;
    let label_w = 50.0f32;
    let head_h = 28.0f32;
    let cell_h = 28.0f32;
    let cell_w = ((ui.available_width() - label_w - 16.0) / cols as f32).clamp(72.0, 200.0);
    let out_cells: Vec<Vec<(usize, usize)>> = msg
        .signals
        .iter()
        .map(|s| {
            let mut cells: Vec<(usize, usize)> = Vec::new();
            for p in signal_bit_positions(s) {
                let pu = p as usize;
                if pu >= total_bits {
                    continue;
                }
                let cell = (pu / 8, cols - 1 - (pu % 8));
                if !cells.contains(&cell) {
                    cells.push(cell);
                }
            }
            cells
        })
        .collect();
    let grid_w = label_w + cols as f32 * cell_w;
    let grid_h = head_h + bytes_shown as f32 * cell_h;
    let mut clicked: Option<usize> = None;
    egui::ScrollArea::both()
        .id_salt(("layout_grid", msg.name.as_str(), bytes_shown))
        .max_height(max_h.max(160.0))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            let (rect, resp) =
                ui.allocate_exact_size(egui::vec2(grid_w, grid_h), Sense::click());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::same(4), pal.card);
            for c in 0..cols {
                let bit = cols - 1 - c;
                let hr = egui::Rect::from_min_size(
                    egui::pos2(rect.left() + label_w + c as f32 * cell_w, rect.top()),
                    egui::vec2(cell_w, head_h),
                );
                painter.rect_filled(hr, 0.0, pal.header);
                painter.text(
                    hr.center(),
                    Align2::CENTER_CENTER,
                    format!("Bit {bit}"),
                    FontId::proportional(11.0),
                    pal.dim,
                );
            }
            painter.text(
                egui::pos2(
                    rect.left() + label_w * 0.5,
                    rect.top() + head_h * 0.5,
                ),
                Align2::CENTER_CENTER,
                "Byte",
                FontId::proportional(10.5),
                pal.dim,
            );
            for r in 0..bytes_shown {
                let ry = rect.top() + head_h + r as f32 * cell_h;
                let lr = egui::Rect::from_min_size(
                    egui::pos2(rect.left(), ry),
                    egui::vec2(label_w, cell_h),
                );
                painter.rect_filled(lr, 0.0, pal.header);
                painter.text(
                    lr.center(),
                    Align2::CENTER_CENTER,
                    format!("{r}"),
                    FontId::proportional(11.0),
                    pal.dim,
                );
                for c in 0..cols {
                    let bit = cols - 1 - c;
                    let abs = r * 8 + bit;
                    let cr = egui::Rect::from_min_size(
                        egui::pos2(rect.left() + label_w + c as f32 * cell_w, ry),
                        egui::vec2(cell_w, cell_h),
                    );
                    if owners[abs].is_empty() {
                        let fill = if abs < frame_bits {
                            pal.faint
                        } else {
                            with_alpha(pal.border, 60)
                        };
                        painter.rect_filled(cr, 0.0, fill);
                        painter.rect_stroke(
                            cr,
                            0.0,
                            Stroke::new(1.0, with_alpha(pal.border, 120)),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
            }
            for (si, _) in msg.signals.iter().enumerate() {
                let cells = &out_cells[si];
                if cells.is_empty() {
                    continue;
                }
                let dimmed = sel.is_some_and(|x| x != si);
                let base = sig_color(si);
                let fill = if dimmed {
                    mix_color(base, pal.card, 0.62)
                } else {
                    mix_color(base, pal.card, 0.30)
                };
                let in_cell = |r: usize, c: usize| cells.contains(&(r, c));
                let mut pending: Vec<(usize, usize, usize)> = Vec::new();
                let mut rects: Vec<(usize, usize, usize, usize)> = Vec::new();
                for r in 0..bytes_shown {
                    let mut runs: Vec<(usize, usize)> = Vec::new();
                    let mut c = 0;
                    while c < cols {
                        if in_cell(r, c) {
                            let c0 = c;
                            while c < cols && in_cell(r, c) {
                                c += 1;
                            }
                            runs.push((c0, c));
                        } else {
                            c += 1;
                        }
                    }
                    let mut next_pending = Vec::new();
                    for (c0, c1) in runs {
                        if let Some(pos) =
                            pending.iter().position(|&(p0, p1, _)| p0 == c0 && p1 == c1)
                        {
                            next_pending.push(pending.remove(pos));
                        } else {
                            next_pending.push((c0, c1, r));
                        }
                    }
                    for (c0, c1, r0) in pending.drain(..) {
                        rects.push((c0, c1, r0, r));
                    }
                    pending = next_pending;
                }
                for (c0, c1, r0) in pending.drain(..) {
                    rects.push((c0, c1, r0, bytes_shown));
                }
                for (c0, c1, r0, r1) in rects {
                    let rr = egui::Rect::from_min_max(
                        egui::pos2(
                            rect.left() + label_w + c0 as f32 * cell_w - 0.4,
                            rect.top() + head_h + r0 as f32 * cell_h - 0.4,
                        ),
                        egui::pos2(
                            rect.left() + label_w + c1 as f32 * cell_w + 0.4,
                            rect.top() + head_h + r1 as f32 * cell_h + 0.4,
                        ),
                    );
                    painter.rect_filled(rr, 0.0, fill);
                }
            }
            for (si, _) in msg.signals.iter().enumerate() {
                let cells = &out_cells[si];
                if cells.is_empty() {
                    continue;
                }
                let dimmed = sel.is_some_and(|x| x != si);
                let base = sig_color(si);
                let edge = if sel == Some(si) {
                    Stroke::new(2.2, pal.text)
                } else if dimmed {
                    Stroke::new(1.4, mix_color(base, pal.card, 0.25))
                } else {
                    Stroke::new(1.4, base)
                };
                let has = |rr: i64, cc: i64| -> bool {
                    if rr < 0 || cc < 0 || cc >= cols as i64 || rr >= bytes_shown as i64 {
                        return false;
                    }
                    cells.contains(&(rr as usize, cc as usize))
                };
                for &(r, c) in cells {
                    let x0 = rect.left() + label_w + c as f32 * cell_w;
                    let y0 = rect.top() + head_h + r as f32 * cell_h;
                    let ri = r as i64;
                    let ci = c as i64;
                    if !has(ri - 1, ci) {
                        painter.line_segment(
                            [egui::pos2(x0, y0), egui::pos2(x0 + cell_w, y0)],
                            edge,
                        );
                    }
                    if !has(ri + 1, ci) {
                        painter.line_segment(
                            [egui::pos2(x0, y0 + cell_h), egui::pos2(x0 + cell_w, y0 + cell_h)],
                            edge,
                        );
                    }
                    if !has(ri, ci - 1) {
                        painter.line_segment(
                            [egui::pos2(x0, y0), egui::pos2(x0, y0 + cell_h)],
                            edge,
                        );
                    }
                    if !has(ri, ci + 1) {
                        painter.line_segment(
                            [egui::pos2(x0 + cell_w, y0), egui::pos2(x0 + cell_w, y0 + cell_h)],
                            edge,
                        );
                    }
                }
            }
            for (si, s) in msg.signals.iter().enumerate() {
                let cells = &out_cells[si];
                if cells.is_empty() {
                    continue;
                }
                let mut best: Option<(usize, usize, usize)> = None;
                let mut rows_seen: Vec<usize> = cells.iter().map(|x| x.0).collect();
                rows_seen.sort_unstable();
                rows_seen.dedup();
                for r in rows_seen {
                    let mut cs: Vec<usize> =
                        cells.iter().filter(|x| x.0 == r).map(|x| x.1).collect();
                    cs.sort_unstable();
                    let mut i = 0;
                    while i < cs.len() {
                        let start = cs[i];
                        let mut end = start + 1;
                        while i + 1 < cs.len() && cs[i + 1] == end {
                            i += 1;
                            end += 1;
                        }
                        let w = end - start;
                        if best.map_or(true, |(_, bs, be)| w > be - bs) {
                            best = Some((r, start, end));
                        }
                        i += 1;
                    }
                }
                if let Some((r, cs, ce)) = best {
                    let rr = egui::Rect::from_min_size(
                        egui::pos2(
                            rect.left() + label_w + cs as f32 * cell_w,
                            rect.top() + head_h + r as f32 * cell_h,
                        ),
                        egui::vec2((ce - cs) as f32 * cell_w, cell_h),
                    );
                    let mux_tag = match &s.mux {
                        MuxType::None => String::new(),
                        MuxType::Multiplexor => "M ".into(),
                        MuxType::Multiplexed(v) => format!("m{v} "),
                        MuxType::MultiplexedAndMultiplexor(v) => format!("m{v}M "),
                    };
                    let txt = format!("{mux_tag}{}", s.name);
                    let col_txt = if sel.is_some_and(|x| x != si) {
                        with_alpha(pal.text, 130)
                    } else {
                        pal.text
                    };
                    let font = if sel == Some(si) {
                        FontId::proportional(13.0)
                    } else {
                        FontId::proportional(12.0)
                    };
                    let gal = painter.layout_no_wrap(txt, font, col_txt);
                    let clip = rr.shrink2(egui::vec2(4.0, 2.0));
                    let pos = egui::pos2(clip.left(), clip.center().y - gal.size().y * 0.5);
                    painter.with_clip_rect(clip).galley(pos, gal, col_txt);
                }
            }
            for abs in 0..total_bits {
                if owners[abs].len() > 1 {
                    let r = abs / 8;
                    let c = cols - 1 - (abs % 8);
                    let cr = egui::Rect::from_min_size(
                        egui::pos2(
                            rect.left() + label_w + c as f32 * cell_w,
                            rect.top() + head_h + r as f32 * cell_h,
                        ),
                        egui::vec2(cell_w, cell_h),
                    )
                    .shrink(1.5);
                    painter.rect_stroke(
                        cr,
                        CornerRadius::same(3),
                        Stroke::new(2.0, pal.err),
                        egui::StrokeKind::Inside,
                    );
                }
            }
            painter.rect_stroke(
                rect,
                CornerRadius::same(4),
                Stroke::new(1.0, pal.border),
                egui::StrokeKind::Inside,
            );
            let cell_at = |pos: egui::Pos2| -> Option<usize> {
                let gx = pos.x - (rect.left() + label_w);
                let gy = pos.y - (rect.top() + head_h);
                if gx < 0.0 || gy < 0.0 {
                    return None;
                }
                let c = (gx / cell_w).floor() as usize;
                let r = (gy / cell_h).floor() as usize;
                if c >= cols || r >= bytes_shown {
                    return None;
                }
                let bit = cols - 1 - c;
                Some(r * 8 + bit)
            };
            if resp.double_clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    if let Some(abs) = cell_at(pos) {
                        if let Some(&si) = owners[abs].first() {
                            clicked = Some(si);
                        }
                    }
                }
            }
            if resp.hovered() {
                if let Some(pos) = ui.ctx().pointer_hover_pos() {
                    if let Some(abs) = cell_at(pos) {
                        let tip = if owners[abs].is_empty() {
                            format!("Byte {} · bit {} (abs {abs}): 未占用", abs / 8, abs % 8)
                        } else {
                            let names: Vec<String> = owners[abs]
                                .iter()
                                .filter_map(|&si| {
                                    msg.signals.get(si).map(|s| {
                                        let mux = match &s.mux {
                                            MuxType::None => String::new(),
                                            MuxType::Multiplexor => " [M]".into(),
                                            MuxType::Multiplexed(v) => format!(" [m{v}]"),
                                            MuxType::MultiplexedAndMultiplexor(v) => {
                                                format!(" [m{v}M]")
                                            }
                                        };
                                        format!(
                                            "{} (start {} len {} {}{mux})",
                                            s.name,
                                            s.start_bit,
                                            s.length,
                                            if s.little_endian { "Intel" } else { "Motorola" }
                                        )
                                    })
                                })
                                .collect();
                            format!(
                                "Byte {} · bit {} (abs {abs}): {}",
                                abs / 8,
                                abs % 8,
                                names.join(" / ")
                            )
                        };
                        resp.clone().on_hover_text(tip);
                    }
                }
            }
        });
    clicked
}
