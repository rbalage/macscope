use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::widgets::TableState;

use crate::collectors::battery::{self, BatteryData};
use crate::collectors::docker::{self, Container, DockerAction, DockerData};
use crate::collectors::files::{self, FilesData};
use crate::collectors::gpu::{self, GpuData};
use crate::collectors::logs::{self, LogConfig, LogLevel, LogLine};
use crate::collectors::ports::PortsData;
use crate::collectors::power::{PowerSample, PowerSampler, PowerUpdate};
use crate::collectors::services::{LaunchdService, ServicesData};
use crate::collectors::system::{ProcRow, SystemCollector, SystemData};
use crate::config::Config;
use crate::event::AppEvent;
use crate::format;
use crate::theme::{ChartBackground, Theme};
use crate::workers;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Processes,
    Gpu,
    Sensors,
    Docker,
    Services,
    Ports,
    Logs,
    Files,
}

impl Tab {
    pub const ALL: [Tab; 9] = [
        Tab::Dashboard,
        Tab::Processes,
        Tab::Gpu,
        Tab::Sensors,
        Tab::Docker,
        Tab::Services,
        Tab::Ports,
        Tab::Logs,
        Tab::Files,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Processes => "Processes",
            Self::Gpu => "GPU / ANE",
            Self::Sensors => "Sensors",
            Self::Docker => "Docker",
            Self::Services => "Services",
            Self::Ports => "Ports",
            Self::Logs => "Logs",
            Self::Files => "File",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Dashboard => "◈",
            Self::Processes => "▤",
            Self::Gpu => "▦",
            Self::Sensors => "◉",
            Self::Docker => "▣",
            Self::Services => "◇",
            Self::Ports => "⇄",
            Self::Logs => "≡",
            Self::Files => "▥",
        }
    }

    pub fn short_title(self) -> &'static str {
        match self {
            Self::Dashboard => "Dash",
            Self::Processes => "Proc",
            Self::Gpu => "GPU",
            Self::Sensors => "Sens",
            Self::Docker => "Dock",
            Self::Services => "Svc",
            Self::Ports => "Port",
            Self::Logs => "Log",
            Self::Files => "File",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "dashboard" | "dash" | "home" => Some(Self::Dashboard),
            "processes" | "proc" | "process" => Some(Self::Processes),
            "gpu" | "ane" => Some(Self::Gpu),
            "sensors" | "sensor" | "power" => Some(Self::Sensors),
            "docker" | "containers" => Some(Self::Docker),
            "services" | "launchd" => Some(Self::Services),
            "ports" | "network" => Some(Self::Ports),
            "logs" | "log" => Some(Self::Logs),
            "files" | "disk" => Some(Self::Files),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessSort {
    Cpu,
    Mem,
    Pid,
    Name,
    User,
    Start,
}

impl ProcessSort {
    fn label(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Mem => "MEM",
            Self::Pid => "PID",
            Self::Name => "NAME",
            Self::User => "USER",
            Self::Start => "START",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Cpu => Self::Mem,
            Self::Mem => Self::Pid,
            Self::Pid => Self::Name,
            Self::Name => Self::User,
            Self::User => Self::Start,
            Self::Start => Self::Cpu,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortFilter {
    All,
    Tcp,
    Udp,
}

impl PortFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "ALL",
            Self::Tcp => "TCP",
            Self::Udp => "UDP",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::All => Self::Tcp,
            Self::Tcp => Self::Udp,
            Self::Udp => Self::All,
        }
    }
}

pub struct History {
    data: Vec<u64>,
    cap: usize,
}

impl History {
    pub fn new(cap: usize) -> Self {
        Self {
            data: Vec::with_capacity(cap),
            cap,
        }
    }

    pub fn push(&mut self, value: u64) {
        if self.data.len() == self.cap {
            self.data.remove(0);
        }
        self.data.push(value);
    }

    pub fn as_slice(&self) -> &[u64] {
        &self.data
    }

    pub fn max(&self) -> u64 {
        self.data.iter().copied().max().unwrap_or(0)
    }
}

pub struct ProcUiState {
    pub table: TableState,
    pub sort: ProcessSort,
    pub desc: bool,
    pub filter: String,
}

pub struct FilesState {
    pub root: PathBuf,
    pub data: FilesData,
    pub table: TableState,
    pub scanning: bool,
    pub has_scanned: bool,
    pub generation: u64,
    pub scan_pid: Arc<AtomicI32>,
}

pub struct LogsState {
    pub lines: Vec<LogLine>,
    pub level: LogLevel,
    pub predicate: String,
    pub paused: bool,
    pub status: String,
    pub generation: u64,
    pub child_pid: Option<u32>,
    pub scroll: usize,
}

pub enum InputAction {
    ProcessFilter,
    LogPredicate,
    FilesRoot,
}

pub struct InputState {
    pub prompt: String,
    pub value: String,
    pub action: InputAction,
}

#[derive(Clone)]
pub enum ConfirmAction {
    KillProcess { pid: u32, name: String },
    DockerStop { id: String, name: String },
    DockerRemove { id: String, name: String },
}

pub enum Modal {
    Help,
    ProcessDetail(ProcRow),
    ContainerDetail(Container),
    ServiceDetail(LaunchdService),
    ThemePicker {
        selected: usize,
    },
    Confirm {
        title: String,
        message: String,
        action: ConfirmAction,
    },
}

pub struct App {
    pub running: bool,
    pub tab: Tab,
    pub theme: Theme,
    pub chart_bg: ChartBackground,
    pub refresh_ms: u64,
    pub last_refresh: Instant,
    pub paused: bool,

    pub sys: SystemData,
    pub gpu: GpuData,
    pub battery: BatteryData,
    pub power: Option<PowerSample>,
    pub power_status: String,
    pub power_error: bool,
    power_sampler: Option<PowerSampler>,

    pub docker: DockerData,
    pub services: ServicesData,
    pub ports: PortsData,
    pub files: FilesState,
    pub logs: LogsState,

    pub cpu_hist: History,
    pub mem_hist: History,
    pub rx_hist: History,
    pub tx_hist: History,
    pub gpu_hist: History,
    pub power_hist: History,
    pub disk_read_hist: History,
    pub disk_write_hist: History,

    pub procs: ProcUiState,
    pub docker_table: TableState,
    pub services_table: TableState,
    pub ports_table: TableState,
    pub service_filter: String,
    pub hide_apple_services: bool,
    pub port_filter: PortFilter,
    pub port_filter_text: String,

    pub modal: Option<Modal>,
    pub input: Option<InputState>,
    pub status: Option<(String, Instant)>,

    tx: Sender<AppEvent>,
    system_collector: SystemCollector,
    files_cache: files::FilesCache,
}

impl App {
    pub fn new(config: Config, tx: Sender<AppEvent>) -> anyhow::Result<Self> {
        let theme = Theme::by_name(&config.theme);
        let chart_bg = ChartBackground::from_name(&config.chart_bg);
        let refresh_ms = config.refresh_ms.max(250);
        let mut system_collector = SystemCollector::new(config.hide_root_processes)?;
        let sys = system_collector.collect();
        let gpu = gpu::sample();
        let battery = battery::sample();

        let files_root = if config.files_root.trim().is_empty() {
            dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"))
        } else {
            expand_path(&config.files_root)
        };

        let files_cache = files::load_cache();
        let mut app = Self {
            running: true,
            tab: Tab::Dashboard,
            theme,
            chart_bg,
            refresh_ms,
            last_refresh: Instant::now(),
            paused: false,
            sys,
            gpu,
            battery,
            power: None,
            power_status: "starting rootless sampler…".into(),
            power_error: false,
            power_sampler: None,
            docker: DockerData::default(),
            services: ServicesData::default(),
            ports: PortsData::default(),
            files: FilesState {
                data: FilesData {
                    root: files_root.display().to_string(),
                    ..Default::default()
                },
                root: files_root,
                table: TableState::default().with_selected(Some(0)),
                scanning: false,
                has_scanned: false,
                generation: 0,
                scan_pid: Arc::new(AtomicI32::new(0)),
            },
            logs: LogsState {
                lines: Vec::new(),
                level: LogLevel::from_name(&config.log_level),
                predicate: config.log_predicate.clone(),
                paused: false,
                status: "starting...".into(),
                generation: 0,
                child_pid: None,
                scroll: 0,
            },
            cpu_hist: History::new(1024),
            mem_hist: History::new(1024),
            rx_hist: History::new(1024),
            tx_hist: History::new(1024),
            gpu_hist: History::new(1024),
            power_hist: History::new(1024),
            disk_read_hist: History::new(1024),
            disk_write_hist: History::new(1024),
            procs: ProcUiState {
                table: TableState::default().with_selected(Some(0)),
                sort: ProcessSort::Cpu,
                desc: true,
                filter: String::new(),
            },
            docker_table: TableState::default().with_selected(Some(0)),
            services_table: TableState::default().with_selected(Some(0)),
            ports_table: TableState::default().with_selected(Some(0)),
            service_filter: String::new(),
            hide_apple_services: true,
            port_filter: PortFilter::All,
            port_filter_text: String::new(),
            modal: None,
            input: None,
            status: None,
            tx: tx.clone(),
            system_collector,
            files_cache,
        };

        app.push_histories();
        workers::spawn_all(tx);
        app.start_power_sampler();
        Ok(app)
    }

    pub fn set_tab(&mut self, tab: Tab) {
        self.tab = tab;
        if tab == Tab::Files && !self.files.has_scanned && !self.files.scanning {
            self.start_file_scan();
        }
        if tab == Tab::Logs && self.logs.child_pid.is_none() {
            self.restart_logs();
        }
    }

    /// Returns true when a new system sample was collected (i.e. the UI
    /// should be redrawn).
    pub fn tick(&mut self) -> bool {
        if self.paused || self.last_refresh.elapsed() < Duration::from_millis(self.refresh_ms) {
            return false;
        }
        self.last_refresh = Instant::now();
        self.sys = self.system_collector.collect();
        self.push_histories();
        self.clamp_process_selection();
        true
    }

    fn push_histories(&mut self) {
        self.cpu_hist
            .push(self.sys.cpu.global.clamp(0.0, 100.0) as u64);
        self.mem_hist
            .push((self.sys.mem_used_ratio() * 100.0).clamp(0.0, 100.0) as u64);
        let (rx, tx) = self.sys.aggregate_net();
        self.rx_hist.push(rx as u64);
        self.tx_hist.push(tx as u64);
        self.gpu_hist
            .push(self.gpu.device_util.clamp(0.0, 100.0) as u64);
        let (read, write) = self.sys.aggregate_disk();
        self.disk_read_hist.push(read as u64);
        self.disk_write_hist.push(write as u64);
    }

    pub fn handle_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::Gpu(data) => self.gpu = *data,
            AppEvent::Battery(data) => self.battery = *data,
            AppEvent::Power(sample) => {
                self.power = Some(*sample);
                self.power_status = "live".into();
                self.power_error = false;
                if let Some(power) = &self.power {
                    let total = power
                        .combined_power_mw
                        .or(power.package_power_mw)
                        .or(power.cpu_power_mw)
                        .unwrap_or(0.0);
                    self.power_hist.push(total.max(0.0) as u64);
                }
            }
            AppEvent::PowerStatus { message, ok } => {
                self.power_status = message;
                self.power_error = !ok;
            }
            AppEvent::Docker(data) => {
                self.docker = *data;
                clamp_table(&mut self.docker_table, self.docker.containers.len());
            }
            AppEvent::Services(data) => self.services = *data,
            AppEvent::Ports(data) => {
                self.ports = *data;
                let len = self.filtered_ports().len();
                clamp_table(&mut self.ports_table, len);
            }
            AppEvent::Files(data) => {
                if data.generation == self.files.generation {
                    let key = data.root.clone();
                    let scanned_at = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    self.files_cache.insert(
                        key,
                        files::CachedScan {
                            data: (*data).clone(),
                            scanned_at,
                        },
                    );
                    let cache = self.files_cache.clone();
                    std::thread::spawn(move || files::save_cache(&cache));
                    self.files.scanning = false;
                    self.files.data = *data;
                    self.files.table.select(Some(0));
                }
            }
            AppEvent::Log { generation, line } => {
                if generation == self.logs.generation && !self.logs.paused {
                    self.logs.lines.push(line);
                    if self.logs.lines.len() > 5000 {
                        self.logs.lines.remove(0);
                    }
                }
            }
            AppEvent::LogStatus {
                generation,
                message,
                ok,
            } => {
                if generation == self.logs.generation {
                    self.logs.status = message;
                    if !ok {
                        self.logs.child_pid = None;
                    }
                }
            }
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('C'))
        {
            self.running = false;
            return;
        }

        if self.input.is_some() {
            self.handle_input_key(key);
            return;
        }
        if self.modal.is_some() {
            self.handle_modal_key(key);
            return;
        }

        match key.code {
            KeyCode::Char('q') => {
                self.running = false;
                return;
            }
            KeyCode::Char('?') => {
                self.modal = Some(Modal::Help);
                return;
            }
            KeyCode::Tab => {
                let next = (self.tab.index() + 1) % Tab::ALL.len();
                self.set_tab(Tab::ALL[next]);
                return;
            }
            KeyCode::BackTab => {
                let prev = (self.tab.index() + Tab::ALL.len() - 1) % Tab::ALL.len();
                self.set_tab(Tab::ALL[prev]);
                return;
            }
            KeyCode::Char(c @ '1'..='9') => {
                let idx = c as usize - '1' as usize;
                self.set_tab(Tab::ALL[idx]);
                return;
            }
            KeyCode::Char('T') => {
                self.open_theme_picker();
                return;
            }
            KeyCode::Char('B') => {
                self.chart_bg = self.chart_bg.next();
                self.set_status(format!(
                    "chart background: {} (B cycles)",
                    self.chart_bg.label()
                ));
                return;
            }
            KeyCode::Char('p') => {
                self.paused = !self.paused;
                self.set_status(if self.paused {
                    "refresh paused".into()
                } else {
                    "refresh resumed".into()
                });
                return;
            }
            KeyCode::Char('R') => {
                self.last_refresh = Instant::now() - Duration::from_secs(60);
                self.tick();
                self.set_status("refreshed".into());
                return;
            }
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.set_refresh(self.refresh_ms.saturating_add(250).min(5000));
                return;
            }
            KeyCode::Char('-') | KeyCode::Char('_') => {
                self.set_refresh(self.refresh_ms.saturating_sub(250).max(250));
                return;
            }
            KeyCode::Esc => {
                if self.tab == Tab::Processes && !self.procs.filter.is_empty() {
                    self.procs.filter.clear();
                    self.clamp_process_selection();
                }
                return;
            }
            _ => {}
        }

        match self.tab {
            Tab::Processes => self.handle_processes_key(key),
            Tab::Gpu => {}
            Tab::Sensors => {}
            Tab::Docker => self.handle_docker_key(key),
            Tab::Services => self.handle_services_key(key),
            Tab::Ports => self.handle_ports_key(key),
            Tab::Logs => self.handle_logs_key(key),
            Tab::Files => self.handle_files_key(key),
            Tab::Dashboard => {}
        }
    }

    fn handle_processes_key(&mut self, key: KeyEvent) {
        let len = self.sorted_process_indices().len();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.move_proc_selection(len, -1),
            KeyCode::Down | KeyCode::Char('j') => self.move_proc_selection(len, 1),
            KeyCode::PageUp => self.move_proc_selection(len, -10),
            KeyCode::PageDown => self.move_proc_selection(len, 10),
            KeyCode::Home => self.procs.table.select(Some(0)),
            KeyCode::End => {
                if len > 0 {
                    self.procs.table.select(Some(len - 1));
                }
            }
            KeyCode::Char('s') => {
                self.procs.sort = self.procs.sort.next();
                self.set_status(format!("sort: {}", self.procs.sort.label()));
            }
            KeyCode::Char('o') => {
                self.procs.desc = !self.procs.desc;
                self.set_status(format!(
                    "order: {}",
                    if self.procs.desc {
                        "descending"
                    } else {
                        "ascending"
                    }
                ));
            }
            KeyCode::Char('/') | KeyCode::Char('f') => {
                self.open_input(InputAction::ProcessFilter);
            }
            KeyCode::Char('x') => {
                self.procs.filter.clear();
                self.clamp_process_selection();
            }
            KeyCode::Enter => self.open_selected_process(),
            KeyCode::Char('K') => self.confirm_kill_selected(),
            _ => {}
        }
    }

    fn handle_docker_key(&mut self, key: KeyEvent) {
        let len = self.docker.containers.len();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => move_table(&mut self.docker_table, len, -1),
            KeyCode::Down | KeyCode::Char('j') => move_table(&mut self.docker_table, len, 1),
            KeyCode::PageUp => move_table(&mut self.docker_table, len, -10),
            KeyCode::PageDown => move_table(&mut self.docker_table, len, 10),
            KeyCode::Enter => {
                if let Some(container) = self.selected_container() {
                    self.modal = Some(Modal::ContainerDetail(container.clone()));
                }
            }
            KeyCode::Char('s') => {
                if let Some(container) = self.selected_container() {
                    docker::action(DockerAction::Start, &container.id);
                    self.set_status(format!("docker start: {}", container.name));
                }
            }
            KeyCode::Char('t') => {
                if let Some(container) = self.selected_container() {
                    self.modal = Some(Modal::Confirm {
                        title: "Stop container".into(),
                        message: format!("Stop {} ({}).", container.name, container.id),
                        action: ConfirmAction::DockerStop {
                            id: container.id.clone(),
                            name: container.name.clone(),
                        },
                    });
                }
            }
            KeyCode::Char('r') => {
                if let Some(container) = self.selected_container() {
                    docker::action(DockerAction::Restart, &container.id);
                    self.set_status(format!("docker restart: {}", container.name));
                }
            }
            KeyCode::Char('d') => {
                if let Some(container) = self.selected_container() {
                    self.modal = Some(Modal::Confirm {
                        title: "Delete container".into(),
                        message: format!(
                            "Permanently delete {} ({}).",
                            container.name, container.id
                        ),
                        action: ConfirmAction::DockerRemove {
                            id: container.id.clone(),
                            name: container.name.clone(),
                        },
                    });
                }
            }
            _ => {}
        }
    }

    fn handle_services_key(&mut self, key: KeyEvent) {
        let len = self.filtered_services().len();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => move_table(&mut self.services_table, len, -1),
            KeyCode::Down | KeyCode::Char('j') => move_table(&mut self.services_table, len, 1),
            KeyCode::PageUp => move_table(&mut self.services_table, len, -10),
            KeyCode::PageDown => move_table(&mut self.services_table, len, 10),
            KeyCode::Char('/') => self.open_input(InputAction::ProcessFilter),
            KeyCode::Char('a') => {
                self.hide_apple_services = !self.hide_apple_services;
                self.set_status(if self.hide_apple_services {
                    "Apple services hidden".into()
                } else {
                    "all services visible".into()
                });
            }
            KeyCode::Enter => {
                if let Some(service) = self.selected_service() {
                    self.modal = Some(Modal::ServiceDetail(service.clone()));
                }
            }
            _ => {}
        }
    }

    fn handle_ports_key(&mut self, key: KeyEvent) {
        let len = self.filtered_ports().len();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => move_table(&mut self.ports_table, len, -1),
            KeyCode::Down | KeyCode::Char('j') => move_table(&mut self.ports_table, len, 1),
            KeyCode::PageUp => move_table(&mut self.ports_table, len, -10),
            KeyCode::PageDown => move_table(&mut self.ports_table, len, 10),
            KeyCode::Char('t') => {
                self.port_filter = self.port_filter.next();
                self.set_status(format!("port filter: {}", self.port_filter.label()));
            }
            KeyCode::Char('/') => {
                self.input = Some(InputState {
                    prompt: "Port filter".into(),
                    value: self.port_filter_text.clone(),
                    action: InputAction::ProcessFilter,
                });
            }
            KeyCode::Char('K') => {
                if let Some(row) = self.selected_port().cloned() {
                    self.modal = Some(Modal::Confirm {
                        title: "Stop process".into(),
                        message: format!(
                            "SIGTERM {} (PID {}) on {}:{}?",
                            row.command, row.pid, row.address, row.port
                        ),
                        action: ConfirmAction::KillProcess {
                            pid: row.pid,
                            name: row.command.clone(),
                        },
                    });
                }
            }
            _ => {}
        }
    }

    fn handle_logs_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(' ') => {
                self.logs.paused = !self.logs.paused;
                if !self.logs.paused {
                    self.logs.scroll = 0;
                }
                self.set_status(if self.logs.paused {
                    "log stream paused (view frozen)".into()
                } else {
                    "following log stream".into()
                });
            }
            KeyCode::Char('c') => {
                self.logs.lines.clear();
                self.logs.scroll = 0;
            }
            KeyCode::Char('l') => {
                self.logs.level = self.logs.level.next();
                self.restart_logs();
                self.set_status(format!("log szint: {}", self.logs.level.label()));
            }
            KeyCode::Char('f') => self.open_input(InputAction::LogPredicate),
            KeyCode::Up | KeyCode::Char('k') => {
                let max = self.logs.lines.len().saturating_sub(1);
                self.logs.scroll = (self.logs.scroll + 1).min(max);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.logs.scroll = self.logs.scroll.saturating_sub(1);
            }
            KeyCode::PageUp => {
                let max = self.logs.lines.len().saturating_sub(1);
                self.logs.scroll = (self.logs.scroll + 20).min(max);
            }
            KeyCode::PageDown => {
                self.logs.scroll = self.logs.scroll.saturating_sub(20);
            }
            KeyCode::Char('g') => {
                self.logs.scroll = self.logs.lines.len().saturating_sub(1);
            }
            KeyCode::Char('G') => {
                self.logs.scroll = 0;
            }
            _ => {}
        }
    }

    fn handle_files_key(&mut self, key: KeyEvent) {
        let len = self.files.data.entries.len();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => move_table(&mut self.files.table, len, -1),
            KeyCode::Down | KeyCode::Char('j') => move_table(&mut self.files.table, len, 1),
            KeyCode::PageUp => move_table(&mut self.files.table, len, -10),
            KeyCode::PageDown => move_table(&mut self.files.table, len, 10),
            KeyCode::Enter => {
                let selected = self.files.table.selected().unwrap_or(0);
                if let Some(entry) = self.files.data.entries.get(selected)
                    && entry.is_dir
                {
                    self.files.root = PathBuf::from(&entry.path);
                    self.start_file_scan();
                }
            }
            KeyCode::Backspace => {
                if let Some(parent) = self.files.root.parent() {
                    self.files.root = parent.to_path_buf();
                    self.start_file_scan();
                }
            }
            KeyCode::Char('d') => self.open_input(InputAction::FilesRoot),
            KeyCode::Char('r') => self.start_file_scan(),
            _ => {}
        }
    }

    fn handle_input_key(&mut self, key: KeyEvent) {
        let mut submit = false;
        let mut cancel = false;
        if let Some(input) = self.input.as_mut() {
            match key.code {
                KeyCode::Esc => cancel = true,
                KeyCode::Enter => submit = true,
                KeyCode::Backspace => {
                    input.value.pop();
                }
                KeyCode::Char(c) if !c.is_control() => input.value.push(c),
                _ => {}
            }
        }
        if cancel {
            self.input = None;
        } else if submit {
            self.submit_input();
        }
    }

    fn submit_input(&mut self) {
        let Some(input) = self.input.take() else {
            return;
        };
        match input.action {
            InputAction::ProcessFilter => match self.tab {
                Tab::Processes => {
                    self.procs.filter = input.value;
                    self.clamp_process_selection();
                }
                Tab::Ports => self.port_filter_text = input.value,
                Tab::Services => self.service_filter = input.value,
                Tab::Docker => {}
                _ => {}
            },
            InputAction::LogPredicate => {
                self.logs.predicate = input.value;
                self.restart_logs();
            }
            InputAction::FilesRoot => {
                let path = expand_path(&input.value);
                self.files.root = path;
                self.start_file_scan();
            }
        }
    }

    fn handle_modal_key(&mut self, key: KeyEvent) {
        let Some(mut modal) = self.modal.take() else {
            return;
        };
        match &mut modal {
            Modal::Help => {
                if matches!(
                    key.code,
                    KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?') | KeyCode::Enter
                ) {
                    return;
                }
            }
            Modal::ProcessDetail(_) | Modal::ContainerDetail(_) | Modal::ServiceDetail(_) => {
                if matches!(key.code, KeyCode::Esc | KeyCode::Char('q') | KeyCode::Enter) {
                    return;
                }
            }
            Modal::ThemePicker { selected } => match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    *selected = selected.saturating_sub(1);
                    self.apply_theme(*selected);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    *selected = (*selected + 1).min(Theme::NAMES.len() - 1);
                    self.apply_theme(*selected);
                }
                KeyCode::Home => {
                    *selected = 0;
                    self.apply_theme(0);
                }
                KeyCode::End => {
                    *selected = Theme::NAMES.len() - 1;
                    self.apply_theme(*selected);
                }
                KeyCode::Enter | KeyCode::Esc | KeyCode::Char('q') => return,
                _ => {}
            },
            Modal::Confirm { action, .. } => match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.execute_confirm(action.clone());
                    return;
                }
                KeyCode::Char('x') | KeyCode::Char('X') => {
                    if let ConfirmAction::KillProcess { pid, name } = action {
                        self.signal_process(*pid, name.clone(), libc::SIGKILL);
                    } else {
                        self.execute_confirm(action.clone());
                    }
                    return;
                }
                KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => return,
                _ => {}
            },
        }
        self.modal = Some(modal);
    }

    fn execute_confirm(&mut self, action: ConfirmAction) {
        match action {
            ConfirmAction::KillProcess { pid, name } => {
                self.signal_process(pid, name, libc::SIGTERM);
            }
            ConfirmAction::DockerStop { id, name } => {
                docker::action(DockerAction::Stop, &id);
                self.set_status(format!("docker stop: {name}"));
            }
            ConfirmAction::DockerRemove { id, name } => {
                docker::action(DockerAction::Remove, &id);
                self.set_status(format!("docker rm: {name}"));
            }
        }
    }

    fn signal_process(&mut self, pid: u32, name: String, signal: i32) {
        if pid <= 1 || pid == std::process::id() {
            self.set_status("cannot stop this process".into());
            return;
        }
        let result = unsafe { libc::kill(pid as i32, signal) };
        if result == 0 {
            let sig = if signal == libc::SIGKILL {
                "SIGKILL"
            } else {
                "SIGTERM"
            };
            self.set_status(format!("{sig} → {name} (PID {pid})"));
        } else {
            let err = std::io::Error::last_os_error();
            self.set_status(format!("kill failed: {err}"));
        }
    }

    fn open_input(&mut self, action: InputAction) {
        let (prompt, value) = match action {
            InputAction::ProcessFilter => (
                "Filter (name / command / user)".to_string(),
                match self.tab {
                    Tab::Processes => self.procs.filter.clone(),
                    Tab::Ports => self.port_filter_text.clone(),
                    Tab::Services => self.service_filter.clone(),
                    _ => String::new(),
                },
            ),
            InputAction::LogPredicate => ("Log predicate".to_string(), self.logs.predicate.clone()),
            InputAction::FilesRoot => (
                "Directory".to_string(),
                self.files.root.display().to_string(),
            ),
        };
        self.input = Some(InputState {
            prompt,
            value,
            action,
        });
    }

    fn open_selected_process(&mut self) {
        let selected = self.procs.table.selected().unwrap_or(0);
        let indices = self.sorted_process_indices();
        if let Some(index) = indices.get(selected)
            && let Some(process) = self.sys.processes.get(*index)
        {
            self.modal = Some(Modal::ProcessDetail(process.clone()));
        }
    }

    fn confirm_kill_selected(&mut self) {
        let selected = self.procs.table.selected().unwrap_or(0);
        let indices = self.sorted_process_indices();
        if let Some(index) = indices.get(selected)
            && let Some(process) = self.sys.processes.get(*index)
        {
            self.modal = Some(Modal::Confirm {
                title: "Stop process".into(),
                message: format!(
                    "{} (PID {}) — y = SIGTERM, x = SIGKILL",
                    process.name, process.pid
                ),
                action: ConfirmAction::KillProcess {
                    pid: process.pid,
                    name: process.name.clone(),
                },
            });
        }
    }

    pub fn sorted_process_indices(&self) -> Vec<usize> {
        let filter = self.procs.filter.to_lowercase();
        let mut indices: Vec<usize> = self
            .sys
            .processes
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                filter.is_empty()
                    || p.name.to_lowercase().contains(&filter)
                    || p.cmd.to_lowercase().contains(&filter)
                    || p.user.to_lowercase().contains(&filter)
            })
            .map(|(i, _)| i)
            .collect();

        indices.sort_by(|&a, &b| {
            let pa = &self.sys.processes[a];
            let pb = &self.sys.processes[b];
            let ordering = match self.procs.sort {
                ProcessSort::Cpu => pa.cpu.total_cmp(&pb.cpu),
                ProcessSort::Mem => pa.rss.cmp(&pb.rss),
                ProcessSort::Pid => pa.pid.cmp(&pb.pid),
                ProcessSort::Name => pa.name.to_lowercase().cmp(&pb.name.to_lowercase()),
                ProcessSort::User => pa.user.cmp(&pb.user),
                ProcessSort::Start => pa.start_time.cmp(&pb.start_time),
            };
            if self.procs.desc {
                ordering.reverse()
            } else {
                ordering
            }
        });
        indices
    }

    fn clamp_process_selection(&mut self) {
        let len = self.sorted_process_indices().len();
        clamp_table(&mut self.procs.table, len);
    }

    fn move_proc_selection(&mut self, len: usize, delta: isize) {
        move_table(&mut self.procs.table, len, delta);
    }

    fn selected_container(&self) -> Option<&Container> {
        let index = self.docker_table.selected().unwrap_or(0);
        self.docker.containers.get(index)
    }

    fn selected_port(&self) -> Option<&crate::collectors::ports::PortRow> {
        let index = self.ports_table.selected().unwrap_or(0);
        self.filtered_ports().get(index).copied()
    }

    fn selected_service(&self) -> Option<&LaunchdService> {
        let index = self.services_table.selected().unwrap_or(0);
        self.filtered_services().get(index).copied()
    }

    pub fn filtered_ports(&self) -> Vec<&crate::collectors::ports::PortRow> {
        let filter = self.port_filter_text.to_lowercase();
        self.ports
            .rows
            .iter()
            .filter(|row| match self.port_filter {
                PortFilter::All => true,
                PortFilter::Tcp => row.proto == "TCP",
                PortFilter::Udp => row.proto == "UDP",
            })
            .filter(|row| {
                filter.is_empty()
                    || row.command.to_lowercase().contains(&filter)
                    || row.user.to_lowercase().contains(&filter)
                    || row.address.contains(&filter)
                    || row.port.to_string().contains(&filter)
            })
            .collect()
    }

    pub fn filtered_services(&self) -> Vec<&LaunchdService> {
        let filter = self.service_filter.to_lowercase();
        self.services
            .launchd
            .iter()
            .filter(|service| {
                !(self.hide_apple_services && service.label.starts_with("com.apple."))
            })
            .filter(|service| filter.is_empty() || service.label.to_lowercase().contains(&filter))
            .collect()
    }

    pub fn start_file_scan(&mut self) {
        self.cancel_file_scan();
        self.files.generation = self.files.generation.wrapping_add(1);
        self.files.scanning = true;
        self.files.has_scanned = true;
        self.files.data.error = None;
        let key = self.files.root.display().to_string();
        self.files.data.root = key.clone();

        if let Some(cached) = self.files_cache.get(&key).cloned() {
            let mut data = cached.data;
            data.generation = self.files.generation;
            data.error = None;
            self.files.data = data;
            self.files.table.select(Some(0));
        } else {
            self.files.data.entries.clear();
            self.files.data.total_bytes = 0;
        }

        let pid_slot = Arc::new(AtomicI32::new(0));
        self.files.scan_pid = Arc::clone(&pid_slot);
        workers::spawn_file_scan(
            self.tx.clone(),
            self.files.root.clone(),
            self.files.generation,
            pid_slot,
        );
    }

    fn cancel_file_scan(&mut self) {
        let pid = self.files.scan_pid.load(Ordering::Relaxed);
        if pid > 0 {
            // du runs in its own process group.
            unsafe {
                libc::kill(-pid, libc::SIGTERM);
            }
        }
    }

    pub fn start_power_sampler(&mut self) {
        self.power_status = "rootless sampler indul… (macmon)".into();
        self.power_error = false;
        let tx = self.tx.clone();
        self.power_sampler = Some(PowerSampler::start(move |update| match update {
            PowerUpdate::Sample(sample) => {
                let _ = tx.send(AppEvent::Power(sample));
            }
            PowerUpdate::Status { message, ok } => {
                let _ = tx.send(AppEvent::PowerStatus { message, ok });
            }
        }));
    }

    pub fn restart_logs(&mut self) {
        self.stop_log_stream();
        self.logs.generation = self.logs.generation.wrapping_add(1);
        self.logs.lines.clear();
        self.logs.scroll = 0;
        self.logs.status = "starting log stream...".into();
        let config = LogConfig {
            level: self.logs.level,
            predicate: self.logs.predicate.clone(),
        };
        self.logs.child_pid = logs::spawn_stream(&config, self.logs.generation, self.tx.clone());
        self.logs.status = if self.logs.child_pid.is_some() {
            "running, waiting for messages...".into()
        } else {
            "log stream failed to start".into()
        };
    }

    fn stop_log_stream(&mut self) {
        if let Some(pid) = self.logs.child_pid.take()
            && pid > 0
        {
            unsafe {
                libc::kill(-(pid as i32), libc::SIGTERM);
            }
        }
    }

    pub fn shutdown(&mut self) {
        self.running = false;
        self.stop_log_stream();
        self.cancel_file_scan();
        self.power_sampler = None;
    }

    fn open_theme_picker(&mut self) {
        let selected = Theme::NAMES
            .iter()
            .position(|name| *name == self.theme.name)
            .unwrap_or(0);
        self.modal = Some(Modal::ThemePicker { selected });
    }

    fn apply_theme(&mut self, index: usize) {
        if let Some(name) = Theme::NAMES.get(index) {
            self.theme = Theme::by_name(name);
        }
    }

    pub fn chart_bg_color(&self, theme: &Theme) -> ratatui::style::Color {
        self.chart_bg.color(theme)
    }

    /// Background used to fade chart colors. `terminal` resolves to the theme
    /// background so the simulated opacity still works on a transparent chart.
    pub fn chart_fade_bg(&self, theme: &Theme) -> ratatui::style::Color {
        let bg = self.chart_bg_color(theme);
        if bg == ratatui::style::Color::Reset {
            theme.bg
        } else {
            bg
        }
    }

    fn set_refresh(&mut self, ms: u64) {
        self.refresh_ms = ms;
        self.set_status(format!("refresh: {}", format::refresh_interval(ms)));
    }

    pub fn set_status(&mut self, message: String) {
        self.status = Some((message, Instant::now()));
    }

    pub fn status_text(&self) -> Option<&str> {
        self.status.as_ref().and_then(|(message, at)| {
            if at.elapsed() < Duration::from_secs(4) {
                Some(message.as_str())
            } else {
                None
            }
        })
    }

    pub fn gpu_power_line(&self) -> Option<String> {
        self.power.as_ref().and_then(|p| {
            let gpu = p.gpu_power_mw?;
            let total = p
                .combined_power_mw
                .or(p.package_power_mw)
                .map(|t| format!(" / {:.1} W", t / 1000.0))
                .unwrap_or_default();
            Some(format!("{:.0} mW{total}", gpu))
        })
    }
}

fn move_table(table: &mut TableState, len: usize, delta: isize) {
    if len == 0 {
        table.select(None);
        return;
    }
    let current = table.selected().unwrap_or(0) as isize;
    let next = (current + delta).clamp(0, len as isize - 1) as usize;
    table.select(Some(next));
}

fn clamp_table(table: &mut TableState, len: usize) {
    if len == 0 {
        table.select(None);
    } else {
        let selected = table.selected().unwrap_or(0).min(len - 1);
        table.select(Some(selected));
    }
}

fn expand_path(input: &str) -> PathBuf {
    let input = input.trim();
    if input == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
    }
    if let Some(rest) = input.strip_prefix("~/")
        && let Some(home) = dirs::home_dir()
    {
        return home.join(rest);
    }
    PathBuf::from(input)
}
