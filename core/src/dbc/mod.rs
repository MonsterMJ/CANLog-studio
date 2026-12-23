use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum MuxType {
    None,
    Multiplexor,
    Multiplexed(u64),
    MultiplexedAndMultiplexor(u64),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttrVal {
    pub name: String,
    pub value: String,
    pub quoted: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttrDef {
    pub name: String,
    /// "" for network scope, otherwise "BO_", "SG_", "BU_", "EV_"
    pub object: String,
    pub value_type: String,
    pub min: String,
    pub max: String,
    pub enum_values: Vec<String>,
    pub default: String,
    pub default_quoted: bool,
    pub has_default: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ValueTable {
    pub name: String,
    pub entries: Vec<(i64, String)>,
}

#[derive(Clone, Debug)]
pub struct Signal {
    pub name: String,
    pub start_bit: u32,
    pub length: u32,
    pub little_endian: bool,
    pub signed: bool,
    pub factor: f64,
    pub offset: f64,
    pub min: f64,
    pub max: f64,
    pub unit: String,
    pub comment: String,
    pub value_table: Vec<(i64, String)>,
    pub mux: MuxType,
    pub receivers: Vec<String>,
    pub attrs: Vec<AttrVal>,
}

#[derive(Clone, Debug)]
pub struct Message {
    pub id: u32,
    pub extended: bool,
    pub name: String,
    pub dlc: u8,
    pub sender: String,
    pub comment: String,
    pub signals: Vec<Signal>,
    pub fd: bool,
    pub attrs: Vec<AttrVal>,
}

#[derive(Clone, Debug, Default)]
pub struct Node {
    pub name: String,
    pub comment: String,
    pub attrs: Vec<AttrVal>,
}

#[derive(Clone, Debug)]
pub struct DecodedSignal {
    pub name: String,
    pub raw: i64,
    pub value: f64,
    pub unit: String,
    pub text: Option<String>,
    pub comment: String,
}

pub struct Database {
    pub path: PathBuf,
    pub name: String,
    pub version: String,
    pub messages: Vec<Message>,
    pub nodes: Vec<Node>,
    pub attr_defs: Vec<AttrDef>,
    pub value_tables: Vec<ValueTable>,
    pub network_comment: String,
    pub network_attrs: Vec<AttrVal>,
    /// Nominal bitrate parsed from `BS_`, in bit/s.
    pub baudrate: Option<u32>,
    header_raw: Vec<String>,
    extras: Vec<String>,
    index: HashMap<(u32, bool), usize>,
}

impl Database {
    pub fn empty() -> Self {
        Self {
            path: PathBuf::new(),
            name: "未命名".into(),
            version: String::new(),
            messages: Vec::new(),
            nodes: Vec::new(),
            attr_defs: Vec::new(),
            value_tables: Vec::new(),
            network_comment: String::new(),
            network_attrs: Vec::new(),
            baudrate: None,
            header_raw: Vec::new(),
            extras: Vec::new(),
            index: HashMap::new(),
        }
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("读取 DBC 失败: {e}"))?;
        let text = decode_text(&bytes);
        Self::parse(path, &text)
    }

    pub fn parse(path: &Path, text: &str) -> Result<Self, String> {
        let mut messages: Vec<Message> = Vec::new();
        let mut nodes: Vec<Node> = Vec::new();
        let mut attr_defs: Vec<AttrDef> = Vec::new();
        let mut value_tables: Vec<ValueTable> = Vec::new();
        let mut version = String::new();
        let mut baudrate: Option<u32> = None;
        let mut header_raw: Vec<String> = Vec::new();
        let mut extras: Vec<String> = Vec::new();
        let mut network_comment = String::new();
        let mut pending_comments: Vec<CmTarget> = Vec::new();
        let mut pending_vals: Vec<(u32, String, Vec<(i64, String)>)> = Vec::new();
        let mut pending_defaults: Vec<(String, String, bool)> = Vec::new();
        let mut pending_attrs: Vec<PendingAttr> = Vec::new();
        let mut current_msg: Option<usize> = None;

        let mut lines = text.lines().peekable();
        while let Some(raw_line) = lines.next() {
            let line = raw_line.trim();
            if line.is_empty() {
                continue;
            }
            if let Some(rest) = line.strip_prefix("BO_ ") {
                if let Some(msg) = parse_bo(rest) {
                    messages.push(msg);
                    current_msg = Some(messages.len() - 1);
                }
                continue;
            }
            if let Some(rest) = line.strip_prefix("SG_ ") {
                if let (Some(ci), Some(sig)) = (current_msg, parse_sg(rest)) {
                    if let Some(m) = messages.get_mut(ci) {
                        m.signals.push(sig);
                    }
                }
                continue;
            }
            if line.starts_with("VERSION") {
                if let Some(rest) = line.strip_prefix("VERSION") {
                    if let Some((v, _)) = take_first_quoted(rest.trim()) {
                        version = v;
                    }
                }
                header_raw.push(line.to_string());
                continue;
            }
            if line.starts_with("NS_") {
                header_raw.push(line.to_string());
                while let Some(next) = lines.peek() {
                    let t = next.trim();
                    if next.starts_with(char::is_whitespace) && !t.is_empty() {
                        header_raw.push((*next).to_string());
                        lines.next();
                    } else {
                        break;
                    }
                }
                continue;
            }
            if line.starts_with("BS_") {
                if let Some((_, rest)) = line.split_once(':') {
                    if let Some(v) = rest
                        .split_whitespace()
                        .next()
                        .and_then(crate::busload::parse_bitrate_value)
                    {
                        baudrate = Some(v);
                    }
                }
                header_raw.push(line.to_string());
                continue;
            }
            if line.starts_with("BU_") {
                let after = &line[3..];
                if after.trim_start().starts_with(':') {
                    if let Some((_, rest)) = line.split_once(':') {
                        for name in rest.split_whitespace() {
                            if !name.is_empty() && !nodes.iter().any(|n| n.name == name) {
                                nodes.push(Node {
                                    name: name.to_string(),
                                    ..Default::default()
                                });
                            }
                        }
                    }
                    continue;
                }
            }
            let first = line.split_whitespace().next().unwrap_or("");
            if is_statement_kw(first) {
                let is_cm = first == "CM_";
                let mut stmt = line.to_string();
                while !stmt_ends(&stmt) {
                    match lines.next() {
                        Some(next) => {
                            if is_cm {
                                stmt.push('\n');
                            } else {
                                stmt.push(' ');
                            }
                            stmt.push_str(next.trim());
                        }
                        None => break,
                    }
                }
                match first {
                    "CM_" => match parse_cm(&stmt) {
                        Some(CmTarget::Network(text)) => network_comment = text,
                        Some(t) => pending_comments.push(t),
                        None => extras.push(stmt),
                    },
                    "VAL_" => match parse_val(&stmt) {
                        Some(v) => pending_vals.push(v),
                        None => extras.push(stmt),
                    },
                    "VAL_TABLE_" => match parse_val_table(&stmt) {
                        Some(v) => value_tables.push(v),
                        None => extras.push(stmt),
                    },
                    "BA_DEF_" => match parse_ba_def(&stmt) {
                        Some(d) => attr_defs.push(d),
                        None => extras.push(stmt),
                    },
                    "BA_DEF_DEF_" => match parse_ba_def_def(&stmt) {
                        Some(d) => pending_defaults.push(d),
                        None => extras.push(stmt),
                    },
                    "BA_" => match parse_ba(&stmt) {
                        Some(a) => pending_attrs.push(a),
                        None => extras.push(stmt),
                    },
                    _ => extras.push(stmt),
                }
                continue;
            }
            extras.push(line.to_string());
        }

        let mut index = HashMap::new();
        for (i, m) in messages.iter().enumerate() {
            index.insert((m.id, m.extended), i);
        }
        let mut db = Self {
            path: path.to_path_buf(),
            name: path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "DBC".into()),
            version,
            messages,
            nodes,
            attr_defs,
            value_tables,
            network_comment,
            network_attrs: Vec::new(),
            baudrate,
            header_raw,
            extras,
            index,
        };
        db.apply_comments(pending_comments);
        db.apply_values(pending_vals);
        db.apply_defaults(pending_defaults);
        db.apply_attrs(pending_attrs);
        db.infer_fd();
        Ok(db)
    }

    pub fn rebuild_index(&mut self) {
        self.index.clear();
        for (i, m) in self.messages.iter().enumerate() {
            self.index.insert((m.id, m.extended), i);
        }
    }

    fn infer_fd(&mut self) {
        for m in &mut self.messages {
            let mut fd = m.dlc > 8;
            for a in &m.attrs {
                if a.name == "VFrameFormat" {
                    let v = a.value.trim().trim_matches('"');
                    if let Ok(n) = v.parse::<i64>() {
                        if n == 14 || n == 15 {
                            fd = true;
                        }
                    } else if v.to_ascii_lowercase().contains("fd") {
                        fd = true;
                    }
                }
            }
            m.fd = fd;
        }
    }

    fn apply_comments(&mut self, comments: Vec<CmTarget>) {
        for c in comments {
            match c {
                CmTarget::Network(text) => self.network_comment = text,
                CmTarget::Node(node, text) => {
                    if let Some(n) = self.nodes.iter_mut().find(|n| n.name == node) {
                        n.comment = text;
                    }
                }
                CmTarget::Message(id, text) => {
                    if let Some(idx) = self.find_index(id) {
                        self.messages[idx].comment = text;
                    }
                }
                CmTarget::Signal(id, sig, text) => {
                    if let Some(idx) = self.find_index(id) {
                        if let Some(s) = self.messages[idx]
                            .signals
                            .iter_mut()
                            .find(|s| s.name == sig)
                        {
                            s.comment = text;
                        }
                    }
                }
            }
        }
    }

    fn apply_values(&mut self, vals: Vec<(u32, String, Vec<(i64, String)>)>) {
        for (id, sig_name, table) in vals {
            if let Some(idx) = self.find_index(id) {
                if let Some(s) = self.messages[idx]
                    .signals
                    .iter_mut()
                    .find(|s| s.name == sig_name)
                {
                    s.value_table = table;
                }
            }
        }
    }

    fn apply_defaults(&mut self, defaults: Vec<(String, String, bool)>) {
        for (name, value, quoted) in defaults {
            if let Some(d) = self.attr_defs.iter_mut().find(|d| d.name == name) {
                d.default = value;
                d.default_quoted = quoted;
                d.has_default = true;
            } else {
                self.attr_defs.push(AttrDef {
                    name,
                    default: value,
                    default_quoted: quoted,
                    has_default: true,
                    ..Default::default()
                });
            }
        }
    }

    fn apply_attrs(&mut self, attrs: Vec<PendingAttr>) {
        for a in attrs {
            let val = AttrVal {
                name: a.name,
                value: a.value,
                quoted: a.quoted,
            };
            match a.target {
                AttrTarget::Network => self.network_attrs.push(val),
                AttrTarget::Node(node) => {
                    if let Some(n) = self.nodes.iter_mut().find(|n| n.name == node) {
                        n.attrs.push(val);
                    }
                }
                AttrTarget::Message(id) => {
                    if let Some(idx) = self.find_index(id) {
                        self.messages[idx].attrs.push(val);
                    }
                }
                AttrTarget::Signal(id, sig) => {
                    if let Some(idx) = self.find_index(id) {
                        if let Some(s) = self.messages[idx]
                            .signals
                            .iter_mut()
                            .find(|s| s.name == sig)
                        {
                            s.attrs.push(val);
                        }
                    }
                }
                AttrTarget::EnvVar(_) => {}
            }
        }
    }

    fn find_index(&self, id_with_flags: u32) -> Option<usize> {
        let extended = (id_with_flags & 0x8000_0000) != 0;
        let id = id_with_flags & 0x1FFF_FFFF;
        self.index.get(&(id, extended)).copied()
    }

    pub fn message(&self, id: u32, extended: bool) -> Option<&Message> {
        self.index.get(&(id, extended)).map(|&i| &self.messages[i])
    }

    pub fn decode(&self, id: u32, extended: bool, data: &[u8]) -> Option<&Message> {
        self.message(id, extended)
    }

    pub fn decode_signals(&self, msg: &Message, data: &[u8]) -> Vec<DecodedSignal> {
        let mut out = Vec::new();
        let mut mux_value: Option<u64> = None;
        for sig in &msg.signals {
            if matches!(
                sig.mux,
                MuxType::Multiplexor | MuxType::MultiplexedAndMultiplexor(_)
            ) {
                if let Some(raw) = extract_raw(data, sig) {
                    mux_value = Some(raw as u64);
                }
                break;
            }
        }
        for sig in &msg.signals {
            match sig.mux {
                MuxType::Multiplexed(v) | MuxType::MultiplexedAndMultiplexor(v) => {
                    if mux_value != Some(v) {
                        continue;
                    }
                }
                _ => {}
            }
            if let Some(raw) = extract_raw(data, sig) {
                let value = raw as f64 * sig.factor + sig.offset;
                let text = sig
                    .value_table
                    .iter()
                    .find(|(k, _)| *k == raw)
                    .map(|(_, s)| s.clone());
                out.push(DecodedSignal {
                    name: sig.name.clone(),
                    raw,
                    value,
                    unit: sig.unit.clone(),
                    text,
                    comment: sig.comment.clone(),
                });
            }
        }
        out
    }

    pub fn to_dbc(&self) -> String {
        let mut out = String::new();
        if self.header_raw.is_empty() {
            out.push_str("VERSION \"\"\n\nNS_ :\n\tNS_DESC_\n\tCM_\n\tBA_DEF_\n\tBA_\n\tVAL_\n\tCAT_DEF_\n\tCAT_\n\tFILTER\n\tBA_DEF_DEF_\n\tEV_DATA_\n\tENVVAR_DATA_\n\tSGTYPE_\n\tSGTYPE_VAL_\n\tBA_DEF_SGTYPE_\n\tBA_SGTYPE_\n\tSIG_TYPE_REF_\n\tVAL_TABLE_\n\tSIG_GROUP_\n\tSIG_VALTYPE_\n\tSIGTYPE_VALTYPE_\n\tBO_TX_BU_\n\tBA_DEF_REL_\n\tBA_REL_\n\tBA_DEF_DEF_REL_\n\tBU_SG_REL_\n\tBU_EV_REL_\n\tBU_BO_REL_\n\tSG_MUL_VAL_\n\n");
            if let Some(b) = self.baudrate {
                out.push_str(&format!("BS_: {b}\n\n"));
            } else {
                out.push_str("BS_:\n\n");
            }
        } else {
            for l in &self.header_raw {
                out.push_str(l);
                out.push('\n');
            }
            out.push('\n');
        }
        let names: Vec<&str> = self.nodes.iter().map(|n| n.name.as_str()).collect();
        out.push_str("BU_: ");
        out.push_str(&names.join(" "));
        out.push_str("\n\n");

        for vt in &self.value_tables {
            out.push_str("VAL_TABLE_ ");
            out.push_str(&vt.name);
            for (k, v) in &vt.entries {
                out.push(' ');
                out.push_str(&k.to_string());
                out.push_str(" \"");
                out.push_str(&escape_dbc_text(v));
                out.push('"');
            }
            out.push_str(" ;\n");
        }
        if !self.value_tables.is_empty() {
            out.push('\n');
        }

        for m in &self.messages {
            out.push_str(&format!(
                "BO_ {} {}: {} {}\n",
                encode_id(m.id, m.extended),
                m.name,
                m.dlc,
                if m.sender.is_empty() {
                    "Vector__XXX"
                } else {
                    m.sender.as_str()
                }
            ));
            for s in &m.signals {
                out.push_str(" SG_ ");
                out.push_str(&s.name);
                match &s.mux {
                    MuxType::None => {}
                    MuxType::Multiplexor => out.push_str(" M"),
                    MuxType::Multiplexed(v) => out.push_str(&format!(" m{v}")),
                    MuxType::MultiplexedAndMultiplexor(v) => out.push_str(&format!(" m{v}M")),
                }
                out.push_str(&format!(
                    " : {}|{}@{}{} ({},{}) [{}|{}] \"{}\" {}\n",
                    s.start_bit,
                    s.length,
                    if s.little_endian { 1 } else { 0 },
                    if s.signed { '-' } else { '+' },
                    fmt_f64(s.factor),
                    fmt_f64(s.offset),
                    fmt_f64(s.min),
                    fmt_f64(s.max),
                    escape_dbc_text(&s.unit),
                    if s.receivers.is_empty() {
                        "Vector__XXX".to_string()
                    } else {
                        s.receivers.join(",")
                    }
                ));
            }
            out.push('\n');
        }

        if !self.network_comment.is_empty() {
            out.push_str(&format!(
                "CM_ \"{}\";\n",
                escape_dbc_text(&self.network_comment)
            ));
        }
        for n in &self.nodes {
            if !n.comment.is_empty() {
                out.push_str(&format!(
                    "CM_ BU_ {} \"{}\";\n",
                    n.name,
                    escape_dbc_text(&n.comment)
                ));
            }
        }
        for m in &self.messages {
            if !m.comment.is_empty() {
                out.push_str(&format!(
                    "CM_ BO_ {} \"{}\";\n",
                    encode_id(m.id, m.extended),
                    escape_dbc_text(&m.comment)
                ));
            }
            for s in &m.signals {
                if !s.comment.is_empty() {
                    out.push_str(&format!(
                        "CM_ SG_ {} {} \"{}\";\n",
                        encode_id(m.id, m.extended),
                        s.name,
                        escape_dbc_text(&s.comment)
                    ));
                }
            }
        }

        for d in &self.attr_defs {
            out.push_str("BA_DEF_ ");
            if !d.object.is_empty() {
                out.push_str(&d.object);
                out.push(' ');
            }
            out.push('"');
            out.push_str(&escape_dbc_text(&d.name));
            out.push_str("\" ");
            out.push_str(&d.value_type);
            match d.value_type.as_str() {
                "ENUM" => {
                    for v in &d.enum_values {
                        out.push_str(" \"");
                        out.push_str(&escape_dbc_text(v));
                        out.push('"');
                        out.push(',');
                    }
                    // input always separates enum entries with commas; trim trailing comma
                    if out.ends_with(',') {
                        out.pop();
                    }
                }
                "INT" | "HEX" | "FLOAT" => {
                    out.push(' ');
                    out.push_str(if d.min.is_empty() { "0" } else { &d.min });
                    out.push(' ');
                    out.push_str(if d.max.is_empty() { "0" } else { &d.max });
                }
                _ => {}
            }
            out.push_str(" ;\n");
        }
        for d in &self.attr_defs {
            if d.has_default {
                out.push_str("BA_DEF_DEF_ \"");
                out.push_str(&escape_dbc_text(&d.name));
                out.push_str("\" ");
                out.push_str(&format_attr_literal(&d.default, d.default_quoted));
                out.push_str(";\n");
            }
        }

        for a in &self.network_attrs {
            out.push_str(&format!(
                "BA_ \"{}\" {};\n",
                escape_dbc_text(&a.name),
                format_attr_literal(&a.value, a.quoted)
            ));
        }
        for n in &self.nodes {
            for a in &n.attrs {
                out.push_str(&format!(
                    "BA_ \"{}\" BU_ {} {};\n",
                    escape_dbc_text(&a.name),
                    n.name,
                    format_attr_literal(&a.value, a.quoted)
                ));
            }
        }
        for m in &self.messages {
            for a in &m.attrs {
                out.push_str(&format!(
                    "BA_ \"{}\" BO_ {} {};\n",
                    escape_dbc_text(&a.name),
                    encode_id(m.id, m.extended),
                    format_attr_literal(&a.value, a.quoted)
                ));
            }
            for s in &m.signals {
                for a in &s.attrs {
                    out.push_str(&format!(
                        "BA_ \"{}\" SG_ {} {} {};\n",
                        escape_dbc_text(&a.name),
                        encode_id(m.id, m.extended),
                        s.name,
                        format_attr_literal(&a.value, a.quoted)
                    ));
                }
            }
        }

        for m in &self.messages {
            for s in &m.signals {
                if s.value_table.is_empty() {
                    continue;
                }
                out.push_str(&format!(
                    "VAL_ {} {}",
                    encode_id(m.id, m.extended),
                    s.name
                ));
                for (k, v) in &s.value_table {
                    out.push_str(&format!(" {} \"{}\"", k, escape_dbc_text(v)));
                }
                out.push_str(" ;\n");
            }
        }
        if !self.extras.is_empty() {
            out.push('\n');
            for e in &self.extras {
                out.push_str(e);
                out.push('\n');
            }
        }
        out
    }
}

enum CmTarget {
    Network(String),
    Node(String, String),
    Message(u32, String),
    Signal(u32, String, String),
}

enum AttrTarget {
    Network,
    Node(String),
    Message(u32),
    Signal(u32, String),
    EnvVar(String),
}

struct PendingAttr {
    name: String,
    value: String,
    quoted: bool,
    target: AttrTarget,
}

fn encode_id(id: u32, extended: bool) -> u32 {
    let id = id & 0x1FFF_FFFF;
    if extended {
        id | 0x8000_0000
    } else {
        id
    }
}

fn fmt_f64(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    if v.fract() == 0.0 && v.abs() < 1e15 {
        return format!("{}", v as i64);
    }
    format!("{v}")
}

fn escape_dbc_text(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn format_attr_literal(value: &str, quoted: bool) -> String {
    if quoted {
        format!("\"{}\"", escape_dbc_text(value))
    } else {
        value.to_string()
    }
}

fn parse_i64_tok(tok: &str) -> Option<i64> {
    if let Some(h) = tok
        .strip_prefix("0x")
        .or_else(|| tok.strip_prefix("0X"))
    {
        i64::from_str_radix(h, 16).ok()
    } else {
        tok.parse().ok()
    }
}

fn is_statement_kw(first: &str) -> bool {
    matches!(
        first,
        "CM_"
            | "VAL_"
            | "VAL_TABLE_"
            | "BA_DEF_"
            | "BA_DEF_DEF_"
            | "BA_"
            | "SIG_VALTYPE_"
            | "SG_MUL_VAL_"
            | "SIG_GROUP_"
            | "BO_TX_BU_"
            | "EV_"
            | "ENVVAR_DATA_"
            | "SGTYPE_"
            | "CAT_DEF_"
            | "CAT_"
            | "FILTER"
            | "BU_SG_REL_"
            | "BU_EV_REL_"
            | "BU_BO_REL_"
            | "BA_DEF_REL_"
            | "BA_REL_"
            | "BA_DEF_DEF_REL_"
    )
}

fn stmt_ends(s: &str) -> bool {
    let mut in_q = false;
    let mut esc = false;
    for ch in s.chars() {
        if esc {
            esc = false;
            continue;
        }
        if ch == '\\' && in_q {
            esc = true;
            continue;
        }
        if ch == '"' {
            in_q = !in_q;
        } else if ch == ';' && !in_q {
            return true;
        }
    }
    false
}

/// Simple tokenizer for DBC statements. Quotes are stripped and flagged.
fn tokenize(s: &str) -> Vec<(String, bool)> {
    let cs: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() || c == ',' || c == ';' {
            i += 1;
            continue;
        }
        if c == '"' {
            i += 1;
            let mut t = String::new();
            while i < cs.len() {
                if cs[i] == '\\' && i + 1 < cs.len() {
                    let n = cs[i + 1];
                    match n {
                        'n' => t.push('\n'),
                        't' => t.push('\t'),
                        other => t.push(other),
                    }
                    i += 2;
                    continue;
                }
                if cs[i] == '"' {
                    i += 1;
                    break;
                }
                t.push(cs[i]);
                i += 1;
            }
            out.push((t, true));
        } else {
            let mut t = String::new();
            while i < cs.len()
                && !cs[i].is_whitespace()
                && cs[i] != ','
                && cs[i] != ';'
            {
                t.push(cs[i]);
                i += 1;
            }
            out.push((t, false));
        }
    }
    out
}

fn take_first_quoted(s: &str) -> Option<(String, &str)> {
    let trimmed = s.trim_start();
    let rest = trimmed.strip_prefix('"')?;
    let mut out = String::new();
    let cs: Vec<char> = rest.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '\\' && i + 1 < cs.len() {
            let n = cs[i + 1];
            match n {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                other => out.push(other),
            }
            i += 2;
            continue;
        }
        if cs[i] == '"' {
            let consumed: usize = rest.chars().take(i + 1).map(|c| c.len_utf8()).sum();
            return Some((out, &rest[consumed..]));
        }
        out.push(cs[i]);
        i += 1;
    }
    Some((out, ""))
}

fn parse_bo(rest: &str) -> Option<Message> {
    // <id> <name>: <dlc> <sender>
    let mut parts = rest.splitn(2, char::is_whitespace);
    let id_tok = parts.next()?.trim();
    let tail = parts.next()?.trim();
    let id_val = parse_id_token(id_tok)?;
    let extended = (id_val & 0x8000_0000) != 0;
    let id = id_val & 0x1FFF_FFFF;

    let colon = tail.find(':')?;
    let name = tail[..colon].trim().to_string();
    let after = tail[colon + 1..].trim();
    let mut fields = after.split_whitespace();
    let dlc: u8 = fields
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8)
        .min(64);
    let sender = fields.next().unwrap_or("").to_string();
    Some(Message {
        id,
        extended,
        name,
        dlc,
        sender,
        comment: String::new(),
        signals: Vec::new(),
        fd: dlc > 8,
        attrs: Vec::new(),
    })
}

fn parse_id_token(tok: &str) -> Option<u32> {
    if let Some(h) = tok
        .strip_prefix("0x")
        .or_else(|| tok.strip_prefix("0X"))
    {
        u32::from_str_radix(h, 16).ok()
    } else {
        tok.parse().ok()
    }
}

fn parse_sg(rest: &str) -> Option<Signal> {
    let colon = rest.find(':')?;
    let head = rest[..colon].trim();
    let tail = rest[colon + 1..].trim();

    let head_tokens: Vec<&str> = head.split_whitespace().collect();
    let name = head_tokens.first()?.to_string();
    let mux = if head_tokens.len() > 1 {
        let m = head_tokens[1];
        if m == "M" {
            MuxType::Multiplexor
        } else if let Some(num) = m.strip_prefix('m') {
            let digits: String = num.chars().take_while(|c| c.is_ascii_digit()).collect();
            let rest_m = &num[digits.len()..];
            digits
                .parse::<u64>()
                .map(|v| {
                    if rest_m.eq_ignore_ascii_case("M") {
                        MuxType::MultiplexedAndMultiplexor(v)
                    } else {
                        MuxType::Multiplexed(v)
                    }
                })
                .unwrap_or(MuxType::None)
        } else {
            MuxType::None
        }
    } else {
        MuxType::None
    };

    // Layout: <start>|<len>@<order><sign> (<factor>,<offset>) [<min>|<max>] "<unit>" <receivers>
    let mut cursor = tail;
    let layout = take_token(&mut cursor)?;
    let layout = if layout.ends_with('+') || layout.ends_with('-') {
        layout
    } else {
        let sign_tok = take_token(&mut cursor).unwrap_or_default();
        format!("{layout}{sign_tok}")
    };

    let (start_bit, length, little_endian, signed) = parse_layout(&layout)?;

    let factor_tok = take_token(&mut cursor)?;
    let (factor, offset) = parse_paren_pair(factor_tok, &mut cursor)?;

    let range_tok = take_token(&mut cursor)?;
    let (min, max) = parse_range(range_tok, &mut cursor)?;

    let unit = if cursor.trim_start().starts_with('"') {
        let (u, rest) = take_quoted(cursor);
        cursor = rest;
        u
    } else {
        String::new()
    };

    let receivers = cursor
        .trim()
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty() && *s != "Vector__XXX")
        .map(|s| s.to_string())
        .collect();

    Some(Signal {
        name,
        start_bit,
        length,
        little_endian,
        signed,
        factor,
        offset,
        min,
        max,
        unit,
        comment: String::new(),
        value_table: Vec::new(),
        mux,
        receivers,
        attrs: Vec::new(),
    })
}

fn take_token(s: &mut &str) -> Option<String> {
    let s_trim = s.trim_start();
    if s_trim.is_empty() {
        *s = s_trim;
        return None;
    }
    if let Some(after_quote) = s_trim.strip_prefix('"') {
        let end = after_quote.find('"').unwrap_or(after_quote.len());
        let token = format!("\"{}\"", &after_quote[..end]);
        *s = &after_quote[(end + 1).min(after_quote.len())..];
        return Some(token);
    }
    let end = s_trim.find(char::is_whitespace).unwrap_or(s_trim.len());
    let token = s_trim[..end].to_string();
    *s = &s_trim[end..];
    Some(token)
}

fn take_quoted(s: &str) -> (String, &str) {
    let trimmed = s.trim_start();
    if let Some(rest) = trimmed.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            return (rest[..end].to_string(), &rest[end + 1..]);
        }
        return (rest.to_string(), "");
    }
    (String::new(), trimmed)
}

fn parse_layout(tok: &str) -> Option<(u32, u32, bool, bool)> {
    let (start_len, order_sign) = tok.split_once('@')?;
    let (start_s, len_s) = start_len.split_once('|')?;
    let start_bit: u32 = start_s.trim().parse().ok()?;
    let length: u32 = len_s.trim().parse().ok()?;
    let mut chars = order_sign.trim().chars();
    let order = chars.next()?;
    let sign = chars.next().unwrap_or('+');
    Some((start_bit, length, order == '1', sign == '-'))
}

fn parse_paren_pair(tok: String, cursor: &mut &str) -> Option<(f64, f64)> {
    let mut full = tok;
    while !full.contains(')') {
        let next = take_token(cursor)?;
        full.push_str(&next);
    }
    let inner = full
        .trim()
        .trim_start_matches('(')
        .trim_end_matches(')');
    let (a, b) = inner.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

fn parse_range(tok: String, cursor: &mut &str) -> Option<(f64, f64)> {
    let mut full = tok;
    while !full.contains(']') {
        let next = take_token(cursor)?;
        full.push_str(&next);
    }
    let inner = full.trim().trim_start_matches('[').trim_end_matches(']');
    let (a, b) = inner.split_once('|')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

fn parse_cm(stmt: &str) -> Option<CmTarget> {
    let rest = stmt.trim().strip_prefix("CM_")?.trim();
    let first_quote = rest.find('"')?;
    let header = rest[..first_quote].trim();
    let (text, _) = take_first_quoted(&rest[first_quote..])?;
    let tokens: Vec<&str> = header.split_whitespace().collect();
    match tokens.as_slice() {
        [] => Some(CmTarget::Network(text)),
        ["BO_", id] => Some(CmTarget::Message(id.parse().ok()?, text)),
        ["SG_", id, sig] => Some(CmTarget::Signal(
            id.parse().ok()?,
            (*sig).to_string(),
            text,
        )),
        ["BU_", node] => Some(CmTarget::Node((*node).to_string(), text)),
        _ => None,
    }
}

fn parse_val(stmt: &str) -> Option<(u32, String, Vec<(i64, String)>)> {
    let rest = stmt.trim().strip_prefix("VAL_")?.trim();
    let toks = tokenize(rest);
    if toks.len() < 2 {
        return None;
    }
    let id: u32 = parse_id_token(&toks[0].0)?;
    if toks[1].1 {
        return None;
    }
    let sig = toks[1].0.clone();
    let mut table = Vec::new();
    let mut i = 2;
    while i + 1 < toks.len() {
        let Some(key) = parse_i64_tok(&toks[i].0) else {
            break;
        };
        let val = toks[i + 1].0.clone();
        table.push((key, val));
        i += 2;
    }
    Some((id, sig, table))
}

fn parse_val_table(stmt: &str) -> Option<ValueTable> {
    let rest = stmt.trim().strip_prefix("VAL_TABLE_")?.trim();
    let toks = tokenize(rest);
    if toks.is_empty() {
        return None;
    }
    let name = toks[0].0.clone();
    let mut entries = Vec::new();
    let mut i = 1;
    while i + 1 < toks.len() {
        let Some(key) = parse_i64_tok(&toks[i].0) else {
            break;
        };
        entries.push((key, toks[i + 1].0.clone()));
        i += 2;
    }
    Some(ValueTable { name, entries })
}

fn parse_ba_def(stmt: &str) -> Option<AttrDef> {
    let toks = tokenize(stmt);
    if toks.len() < 3 {
        return None;
    }
    let mut i = 1;
    let mut object = String::new();
    if !toks[i].1
        && matches!(toks[i].0.as_str(), "BO_" | "SG_" | "BU_" | "EV_")
    {
        object = toks[i].0.clone();
        i += 1;
    }
    let name = toks.get(i)?.0.clone();
    i += 1;
    let value_type = toks.get(i)?.0.to_ascii_uppercase();
    i += 1;
    let mut min = String::new();
    let mut max = String::new();
    let mut enum_values = Vec::new();
    match value_type.as_str() {
        "ENUM" => {
            while i < toks.len() {
                enum_values.push(toks[i].0.clone());
                i += 1;
            }
        }
        "INT" | "HEX" | "FLOAT" => {
            if let Some(a) = toks.get(i) {
                min = a.0.clone();
            }
            if let Some(b) = toks.get(i + 1) {
                max = b.0.clone();
            }
        }
        _ => {}
    }
    Some(AttrDef {
        name,
        object,
        value_type,
        min,
        max,
        enum_values,
        default: String::new(),
        default_quoted: false,
        has_default: false,
    })
}

fn parse_ba_def_def(stmt: &str) -> Option<(String, String, bool)> {
    let toks = tokenize(stmt);
    if toks.len() < 3 {
        return None;
    }
    Some((toks[1].0.clone(), toks[2].0.clone(), toks[2].1))
}

fn parse_ba(stmt: &str) -> Option<PendingAttr> {
    let toks = tokenize(stmt);
    if toks.len() < 3 {
        return None;
    }
    let name = toks[1].0.clone();
    let scope = if !toks[2].1 { toks[2].0.as_str() } else { "" };
    match scope {
        "BO_" => {
            let id: u32 = parse_id_token(&toks[3].0)?;
            let v = toks.get(4)?;
            Some(PendingAttr {
                name,
                value: v.0.clone(),
                quoted: v.1,
                target: AttrTarget::Message(id),
            })
        }
        "SG_" => {
            let id: u32 = parse_id_token(&toks[3].0)?;
            let sig = toks[4].0.clone();
            let v = toks.get(5)?;
            Some(PendingAttr {
                name,
                value: v.0.clone(),
                quoted: v.1,
                target: AttrTarget::Signal(id, sig),
            })
        }
        "BU_" => {
            let node = toks[3].0.clone();
            let v = toks.get(4)?;
            Some(PendingAttr {
                name,
                value: v.0.clone(),
                quoted: v.1,
                target: AttrTarget::Node(node),
            })
        }
        "EV_" => {
            let env = toks[3].0.clone();
            let v = toks.get(4)?;
            Some(PendingAttr {
                name,
                value: v.0.clone(),
                quoted: v.1,
                target: AttrTarget::EnvVar(env),
            })
        }
        _ => Some(PendingAttr {
            name,
            value: toks[2].0.clone(),
            quoted: toks[2].1,
            target: AttrTarget::Network,
        }),
    }
}

pub fn extract_bits(data: &[u8], start_bit: u32, length: u32, little_endian: bool) -> Option<u64> {
    if length == 0 || length > 64 {
        return None;
    }
    let mut value: u64 = 0;
    if little_endian {
        for i in 0..length {
            let p = start_bit + i;
            let byte = *data.get((p / 8) as usize)?;
            let bit = ((byte >> (p % 8)) & 1) as u64;
            value |= bit << i;
        }
    } else {
        let mut p = start_bit;
        for _ in 0..length {
            let byte = *data.get((p / 8) as usize)?;
            let bit = ((byte >> (p % 8)) & 1) as u64;
            value = (value << 1) | bit;
            if p % 8 == 0 {
                p += 15;
            } else {
                p -= 1;
            }
        }
    }
    Some(value)
}

pub fn extract_raw(data: &[u8], sig: &Signal) -> Option<i64> {
    let bits = extract_bits(data, sig.start_bit, sig.length, sig.little_endian)?;
    if sig.signed && sig.length < 64 {
        let shift = 64 - sig.length;
        Some(((bits << shift) as i64) >> shift)
    } else {
        Some(bits as i64)
    }
}

/// Returns the absolute bit positions (byte*8 + bit) occupied by a signal.
pub fn signal_bit_positions(sig: &Signal) -> Vec<u32> {
    let mut out = Vec::new();
    if sig.length == 0 || sig.length > 64 {
        return out;
    }
    if sig.little_endian {
        for i in 0..sig.length {
            out.push(sig.start_bit + i);
        }
    } else {
        let mut p = sig.start_bit as i64;
        for _ in 0..sig.length {
            if p < 0 {
                break;
            }
            out.push(p as u32);
            if p % 8 == 0 {
                p += 15;
            } else {
                p -= 1;
            }
        }
    }
    out
}

pub fn decode_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => {
            let (cow, _, _) = encoding_rs::GBK.decode(bytes);
            cow.into_owned()
        }
    }
}
