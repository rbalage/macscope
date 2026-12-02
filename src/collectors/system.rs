use anyhow::Result;
use serde::Serialize;
use std::process::Command;
use std::time::Instant;
use sysinfo::{
    Components, Disks, Networks, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind, Users,
};

#[derive(Debug, Clone, Default, Serialize)]
pub struct HostInfo {
    pub hostname: String,
    pub os: String,
    pub kernel: String,
    pub arch: String,
    pub uptime: u64,
    pub load1: f64,
    pub load5: f64,
    pub load15: f64,
    pub cpu_brand: String,
    pub logical_cores: usize,
    pub physical_cores: usize,
    pub p_cores: usize,
    pub e_cores: usize,
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct CpuInfo {
    pub global: f32,
    pub frequency_mhz: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct MemInfo {
    pub pressure: u8,
    pub total: u64,
    pub used: u64,
    pub available: u64,
    pub free: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub wired: u64,
    pub compressed: u64,
    pub active: u64,
    pub inactive: u64,
    pub file_backed: u64,
    pub anonymous: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount: String,
    pub fs: String,
    pub total: u64,
    pub available: u64,
    pub read_bps: f64,
    pub write_bps: f64,
    pub read_total: u64,
    pub write_total: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct NetInfo {
    pub name: String,
    pub ip: String,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pub rx_total: u64,
    pub tx_total: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ProcRow {
    pub pid: u32,
    pub ppid: Option<u32>,
    pub user: String,
    pub cpu: f32,
    pub mem_pct: f32,
    pub rss: u64,
    pub vsz: u64,
    pub name: String,
    pub cmd: String,
    pub status: String,
    pub start_time: u64,
    pub run_time: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Temperature {
    pub label: String,
    pub celsius: f32,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SystemData {
    pub host: HostInfo,
    pub cpu: CpuInfo,
    pub cores: Vec<f32>,
    pub mem: MemInfo,
    pub disks: Vec<DiskInfo>,
    pub nets: Vec<NetInfo>,
    pub processes: Vec<ProcRow>,
    pub temperatures: Vec<Temperature>,
}

pub struct SystemCollector {
    sys: System,
    networks: Networks,
    disks: Disks,
    users: Users,
    components: Components,
    last: Instant,
    tick: u64,
    host: HostInfo,
    hide_root: bool,
    vm: VmBreakdown,
    mem_pressure: u8,
}

impl SystemCollector {
    pub fn new(hide_root_processes: bool) -> Result<Self> {
        let mut sys = System::new_all()?;
        // First CPU sample needs a short interval to become meaningful.
        std::thread::sleep(std::time::Duration::from_millis(250));
        sys.refresh_cpu_usage();

        let networks = Networks::new_with_refreshed_list()?;
        let disks = Disks::new_with_refreshed_list()?;
        let users = Users::new_with_refreshed_list()?;
        let components = Components::new_with_refreshed_list()?;

        let logical = sys.cpus().len();
        let p_cores = sysctl_usize("hw.perflevel0.logicalcpu").unwrap_or(0);
        let e_cores = sysctl_usize("hw.perflevel1.logicalcpu").unwrap_or(0);
        let physical = System::physical_core_count().unwrap_or(logical);
        let cpu_brand = sys
            .cpus()
            .first()
            .map(|c| c.brand().to_string())
            .filter(|b| !b.is_empty())
            .unwrap_or_else(|| "Apple Silicon".to_string());

        let host = HostInfo {
            hostname: System::host_name().unwrap_or_else(|_| "mac".into()),
            os: System::long_os_version().unwrap_or_else(|_| "macOS".into()),
            kernel: System::kernel_version().unwrap_or_default(),
            arch: System::cpu_arch(),
            uptime: System::uptime().unwrap_or(0),
            load1: 0.0,
            load5: 0.0,
            load15: 0.0,
            cpu_brand,
            logical_cores: logical,
            physical_cores: physical,
            p_cores,
            e_cores,
        };

        Ok(Self {
            sys,
            networks,
            disks,
            users,
            components,
            last: Instant::now(),
            tick: 0,
            host,
            hide_root: hide_root_processes,
            vm: VmBreakdown::default(),
            mem_pressure: sysctl_usize("kern.memorystatus_vm_pressure_level").unwrap_or(1) as u8,
        })
    }

    pub fn collect(&mut self) -> SystemData {
        let elapsed = self.last.elapsed().as_secs_f64().max(0.05);
        self.last = Instant::now();
        self.tick = self.tick.wrapping_add(1);

        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .with_user(UpdateKind::OnlyIfNotSet)
                .with_cmd(UpdateKind::OnlyIfNotSet),
        );
        self.networks.refresh(true);
        self.disks.refresh(true);

        if self.tick % 2 == 1 {
            self.vm = read_vm_stat().unwrap_or_default();
        }
        if self.tick % 5 == 1 {
            self.components.refresh(true);
        }
        if self.tick % 10 == 1 {
            self.mem_pressure =
                sysctl_usize("kern.memorystatus_vm_pressure_level").unwrap_or(1) as u8;
        }

        let load = System::load_average().ok();
        let mut host = self.host.clone();
        host.uptime = System::uptime().unwrap_or(0);
        if let Some(load) = load {
            host.load1 = load.one;
            host.load5 = load.five;
            host.load15 = load.fifteen;
        }

        let total_mem = self.sys.total_memory();
        let vm = &self.vm;

        let mem = MemInfo {
            pressure: self.mem_pressure,
            total: total_mem,
            used: self.sys.used_memory(),
            available: self.sys.available_memory(),
            free: self.sys.free_memory(),
            swap_total: self.sys.total_swap(),
            swap_used: self.sys.used_swap(),
            wired: vm.wired,
            compressed: vm.compressed,
            active: vm.active,
            inactive: vm.inactive,
            file_backed: vm.file_backed,
            anonymous: vm.anonymous,
        };

        let disks = self
            .disks
            .iter()
            .filter(|d| d.total_space() > 0)
            .filter(|d| {
                let mount = d.mount_point().to_string_lossy();
                !mount.starts_with("/System/Volumes")
                    && !mount.starts_with("/private/")
                    && !mount.starts_with("/dev")
            })
            .map(|d| {
                let usage = d.usage();
                let mount = d.mount_point().to_string_lossy().to_string();
                let name = d.name().to_string_lossy().to_string();
                DiskInfo {
                    name: if name.is_empty() { mount.clone() } else { name },
                    mount,
                    fs: d.file_system().to_string_lossy().to_string(),
                    total: d.total_space(),
                    available: d.available_space(),
                    read_bps: usage.read_bytes as f64 / elapsed,
                    write_bps: usage.written_bytes as f64 / elapsed,
                    read_total: usage.total_read_bytes,
                    write_total: usage.total_written_bytes,
                }
            })
            .collect();

        let nets = self
            .networks
            .iter()
            .filter(|(name, _)| !is_noise_interface(name.to_string_lossy().as_ref()))
            .map(|(name, data)| NetInfo {
                name: name.to_string_lossy().to_string(),
                ip: data
                    .ip_networks()
                    .iter()
                    .find(|network| network.addr.is_ipv4())
                    .or_else(|| data.ip_networks().first())
                    .map(|network| network.addr.to_string())
                    .unwrap_or_default(),
                rx_bps: data.received() as f64 / elapsed,
                tx_bps: data.transmitted() as f64 / elapsed,
                rx_total: data.total_received(),
                tx_total: data.total_transmitted(),
            })
            .collect();

        let processes = self
            .sys
            .processes()
            .iter()
            .filter(|(_, p)| {
                !(self.hide_root
                    && p.user_id()
                        .and_then(|uid| self.users.get_user_by_id(uid))
                        .is_some_and(|u| u.name() == "root"))
            })
            .map(|(pid, p)| {
                let name = p.name().to_string_lossy().to_string();
                let cmd = p
                    .cmd()
                    .iter()
                    .map(|s| s.to_string_lossy())
                    .collect::<Vec<_>>()
                    .join(" ");
                let user = p
                    .user_id()
                    .and_then(|uid| self.users.get_user_by_id(uid))
                    .map(|u| u.name().to_string())
                    .unwrap_or_else(|| "-".into());
                let rss = p.memory();
                ProcRow {
                    pid: pid.as_u32(),
                    ppid: p.parent().map(|p| p.as_u32()),
                    user,
                    cpu: p.cpu_usage(),
                    mem_pct: if total_mem > 0 {
                        rss as f32 / total_mem as f32 * 100.0
                    } else {
                        0.0
                    },
                    rss,
                    vsz: p.virtual_memory(),
                    name,
                    cmd,
                    status: status_short(p.status()),
                    start_time: p.start_time(),
                    run_time: p.run_time(),
                }
            })
            .collect();

        let temperatures = self
            .components
            .iter()
            .filter_map(|c| {
                c.temperature().map(|t| Temperature {
                    label: c.label().to_string(),
                    celsius: t,
                })
            })
            .collect();

        SystemData {
            host,
            cpu: CpuInfo {
                global: self.sys.global_cpu_usage(),
                frequency_mhz: self
                    .sys
                    .cpus()
                    .iter()
                    .map(|c| c.frequency())
                    .max()
                    .unwrap_or(0),
            },
            cores: self.sys.cpus().iter().map(|c| c.usage()).collect(),
            mem,
            disks,
            nets,
            processes,
            temperatures,
        }
    }
}

impl SystemData {
    pub fn aggregate_net(&self) -> (f64, f64) {
        self.nets
            .iter()
            .fold((0.0, 0.0), |(rx, tx), n| (rx + n.rx_bps, tx + n.tx_bps))
    }

    pub fn aggregate_disk(&self) -> (f64, f64) {
        self.disks
            .iter()
            .fold((0.0, 0.0), |(r, w), d| (r + d.read_bps, w + d.write_bps))
    }

    pub fn mem_used_ratio(&self) -> f64 {
        if self.mem.total == 0 {
            0.0
        } else {
            self.mem.used as f64 / self.mem.total as f64
        }
    }

    /// Non-overlapping memory view: `used` is app + wired + compressed, so
    /// available is simply total - used (cached files, free and reclaimable
    /// pages). sysinfo's `available` counts active pages too, which overlaps
    /// `used` and made used + available exceed the installed memory.
    pub fn mem_available_effective(&self) -> u64 {
        self.mem.total.saturating_sub(self.mem.used)
    }

    /// App memory (anonymous pages), clamped to the used total.
    pub fn mem_app(&self) -> u64 {
        self.mem.anonymous.min(self.mem.used)
    }

    /// File-backed cache, which macOS can reclaim.
    pub fn mem_cached(&self) -> u64 {
        self.mem.file_backed.min(self.mem_available_effective())
    }

    /// Reclaimable pages not classified as file-backed cache or free.
    pub fn mem_other(&self) -> u64 {
        self.mem_available_effective()
            .saturating_sub(self.mem_cached())
            .saturating_sub(self.mem.free)
    }

    pub fn mem_pressure_label(&self) -> (&'static str, u8) {
        match self.mem.pressure {
            2 => ("Warning", 2),
            4 => ("Critical", 4),
            _ => ("Normal", 1),
        }
    }

    pub fn describe_cores(&self) -> String {
        let h = &self.host;
        if h.p_cores > 0 && h.e_cores > 0 {
            format!(
                "{} cores ({}P + {}E)",
                h.logical_cores, h.p_cores, h.e_cores
            )
        } else {
            format!("{} cores", h.logical_cores)
        }
    }

    pub fn top_by_cpu(&self, n: usize) -> Vec<&ProcRow> {
        let mut procs: Vec<&ProcRow> = self.processes.iter().collect();
        procs.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
        procs.truncate(n);
        procs
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct VmBreakdown {
    pub active: u64,
    pub inactive: u64,
    pub wired: u64,
    pub compressed: u64,
    pub free: u64,
    pub file_backed: u64,
    pub anonymous: u64,
}

pub fn parse_vm_stat(text: &str) -> VmBreakdown {
    let page_size = text
        .lines()
        .next()
        .and_then(|line| {
            let start = line.find("page size of ")? + "page size of ".len();
            let end = line[start..].find(' ')? + start;
            line[start..end].parse::<u64>().ok()
        })
        .unwrap_or(4096);

    let mut out = VmBreakdown::default();
    for line in text.lines().skip(1) {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().trim_matches('"');
        let value = value.trim().trim_end_matches('.').trim();
        let Ok(pages) = value.parse::<u64>() else {
            continue;
        };
        let bytes = pages.saturating_mul(page_size);
        match key {
            "Pages active" => out.active = bytes,
            "Pages inactive" => out.inactive = bytes,
            "Pages wired down" => out.wired = bytes,
            "Pages occupied by compressor" => out.compressed = bytes,
            "Pages free" => out.free = bytes,
            "File-backed pages" => out.file_backed = bytes,
            "Anonymous pages" => out.anonymous = bytes,
            _ => {}
        }
    }
    out
}

fn read_vm_stat() -> Result<VmBreakdown> {
    let output = Command::new("vm_stat").output()?;
    if !output.status.success() {
        anyhow::bail!("vm_stat failed");
    }
    Ok(parse_vm_stat(&String::from_utf8_lossy(&output.stdout)))
}

fn sysctl_usize(key: &str) -> Option<usize> {
    let output = Command::new("sysctl").arg("-n").arg(key).output().ok()?;
    String::from_utf8_lossy(&output.stdout).trim().parse().ok()
}

fn is_noise_interface(name: &str) -> bool {
    const NOISE: &[&str] = &[
        "lo0", "lo1", "gif0", "stf0", "awdl0", "llw0", "anpi1", "anpi2", "anpi0", "bridge0", "ap1",
        "en5",
    ];
    NOISE.contains(&name)
}

fn status_short(status: sysinfo::ProcessStatus) -> String {
    let text = format!("{status:?}");
    match text.as_str() {
        "Run" => "Run",
        "Sleep" | "Idle" => "Sleep",
        "Stop" => "Stop",
        "Zombie" => "Zombie",
        "Dead" => "Dead",
        "Tracing" => "Trace",
        "UninterruptibleDiskSleep" => "D-Sleep",
        _ => "Other",
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "Mach Virtual Memory Statistics: (page size of 16384 bytes)\n\
Pages free:                                     5593.\n\
Pages active:                                 410800.\n\
Pages inactive:                               409022.\n\
Pages speculative:                               399.\n\
Pages wired down:                             134699.\n\
Pages occupied by compressor:                  48700.\n\
File-backed pages:                            290670.\n\
Anonymous pages:                              529551.\n";

    #[test]
    fn pressure_defaults_to_normal() {
        let data = SystemData::default();
        assert_eq!(data.mem_pressure_label(), ("Normal", 1));
    }

    #[test]
    fn parses_vm_stat() {
        let vm = parse_vm_stat(SAMPLE);
        assert_eq!(vm.wired, 134_699 * 16_384);
        assert_eq!(vm.compressed, 48_700 * 16_384);
        assert_eq!(vm.active, 410_800 * 16_384);
    }
}
