use clap::Parser;
use std::path::PathBuf;

/// All-in-one TUI system monitor for macOS.
#[derive(Parser, Debug)]
#[command(name = "macscope", version, about)]
pub struct Cli {
    /// Path to the config file
    #[arg(short, long)]
    pub config: Option<PathBuf>,

    /// Refresh interval in milliseconds (overrides config)
    #[arg(short, long)]
    pub interval: Option<u64>,

    /// Start on a specific tab (dashboard, processes, gpu, sensors, docker,
    /// services, ports, logs, files)
    #[arg(long)]
    pub tab: Option<String>,

    /// Print one JSON snapshot and exit (no TUI)
    #[arg(long)]
    pub dump: bool,

    /// Render one frame as plain text and exit (no TUI)
    #[arg(long)]
    pub snapshot: bool,

    /// Theme override (tokyo-night, catppuccin, gruvbox, nord, mono)
    #[arg(long)]
    pub theme: Option<String>,

    /// Write an example config file (if missing) and exit
    #[arg(long)]
    pub init_config: bool,
}
