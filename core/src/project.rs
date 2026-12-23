use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BusKind {
    Can,
    CanFd,
    Eth,
}

impl BusKind {
    pub fn label(&self) -> &'static str {
        match self {
            BusKind::Can => "CAN",
            BusKind::CanFd => "CAN FD",
            BusKind::Eth => "ETH",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct BusConfig {
    pub name: String,
    pub channel: u8,
    pub kind: BusKind,
    /// Path to the DBC file, relative to the project file when possible.
    pub dbc: Option<String>,
}

fn default_true() -> bool {
    true
}

fn default_can_tp_channel() -> u8 {
    1
}

/// One request/response ID pair used by an ISO-TP diagnostic link.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanTpIdGroup {
    #[serde(default)]
    pub req_id: u32,
    #[serde(default)]
    pub resp_id: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub func_id: Option<u32>,
}

/// CAN-TP (ISO 15765-2) channel configuration, up to 3 ID groups per entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanTpConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_can_tp_channel")]
    pub channel: u8,
    #[serde(default)]
    pub extended: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<CanTpIdGroup>,
}

impl Default for CanTpConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            name: String::new(),
            channel: 1,
            extended: false,
            groups: Vec::new(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub buses: Vec<BusConfig>,
    /// Graphics curve configurations, schema matches the UI `GraphConfig`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub graph_configs: Vec<serde_json::Value>,
    /// CAN-TP (ISO 15765-2) diagnostic ID configurations.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub can_tp: Vec<CanTpConfig>,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            name: "未命名工程".into(),
            buses: Vec::new(),
            graph_configs: Vec::new(),
            can_tp: Vec::new(),
        }
    }
}

impl Project {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("读取工程失败: {e}"))?;
        serde_json::from_str(&text).map_err(|e| format!("解析工程失败: {e}"))
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| format!("保存工程失败: {e}"))
    }

    pub fn resolve_dbc(&self, project_path: &Path, dbc: &str) -> PathBuf {
        let p = Path::new(dbc);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            project_path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(dbc)
        }
    }

    pub fn relativize(project_path: &Path, dbc: &Path) -> String {
        let base = project_path.parent().unwrap_or_else(|| Path::new("."));
        if let (Ok(b), Ok(d)) = (base.canonicalize(), dbc.canonicalize()) {
            if let Ok(rel) = d.strip_prefix(&b) {
                return rel.to_string_lossy().replace('\\', "/");
            }
        }
        dbc.to_string_lossy().replace('\\', "/")
    }

    pub fn bus_by_channel(&self, channel: u8) -> Option<&BusConfig> {
        self.buses.iter().find(|b| b.channel == channel)
    }
}
