use anyhow::Result;
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Config {
    /// UI refresh interval in milliseconds.
    pub refresh_ms: u64,
    /// Theme name: sonoma, sequoia, graphite, midnight, tokyo-night, catppuccin, gruvbox, nord, mono.
    pub theme: String,
    /// Chart background: panel (default), terminal, subtle, dark.
    pub chart_bg: String,
    /// Hide processes owned by root.
    pub hide_root_processes: bool,
    /// Initial log level: error, default, info, debug.
    pub log_level: String,
    /// Initial `log stream` predicate (empty = all).
    pub log_predicate: String,
    /// Root directory for the Files tab (empty = $HOME).
    pub files_root: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            refresh_ms: 1000,
            theme: "sonoma".into(),
            chart_bg: "panel".into(),
            hide_root_processes: false,
            log_level: "error".into(),
            log_predicate: String::new(),
            files_root: String::new(),
        }
    }
}

impl Config {
    pub fn load(path: Option<&Path>) -> Self {
        let path = path.map(Path::to_path_buf).unwrap_or_else(default_path);
        match std::fs::read_to_string(&path) {
            Ok(text) => match toml::from_str::<Config>(&text) {
                Ok(cfg) => cfg,
                Err(err) => {
                    eprintln!("macscope: config parse error in {}: {err}", path.display());
                    Config::default()
                }
            },
            Err(_) => Config::default(),
        }
    }
}

pub fn default_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("macscope")
        .join("config.toml")
}

/// Writes an example config if none exists. Returns the path.
pub fn ensure_example() -> Result<PathBuf> {
    let path = default_path();
    if !path.exists()
        && let Some(parent) = path.parent()
    {
        std::fs::create_dir_all(parent)?;
        std::fs::write(
            &path,
            r#"# macscope configuration
refresh_ms = 1000
theme = "sonoma"            # sonoma | sequoia | graphite | midnight | tokyo-night | catppuccin | gruvbox | nord | dracula | rose-pine | kanagawa | everforest | one-dark | solarized-dark | amoled | amoled-violet | amoled-ember | mono
chart_bg = "panel"           # panel | terminal | subtle | dark (B cycles)
hide_root_processes = false
log_level = "error"          # error | default | info | debug
log_predicate = ""           # e.g. 'process == "WindowServer"'
files_root = ""              # empty = $HOME
"#,
        )?;
    }
    Ok(path)
}
