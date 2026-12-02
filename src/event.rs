use crate::collectors::battery::BatteryData;
use crate::collectors::docker::DockerData;
use crate::collectors::files::FilesData;
use crate::collectors::gpu::GpuData;
use crate::collectors::logs::LogLine;
use crate::collectors::ports::PortsData;
use crate::collectors::power::PowerSample;
use crate::collectors::services::ServicesData;

pub enum AppEvent {
    Gpu(Box<GpuData>),
    Battery(Box<BatteryData>),
    Power(Box<PowerSample>),
    PowerStatus {
        message: String,
        ok: bool,
    },
    Docker(Box<DockerData>),
    Services(Box<ServicesData>),
    Ports(Box<PortsData>),
    Files(Box<FilesData>),
    Log {
        generation: u64,
        line: LogLine,
    },
    LogStatus {
        generation: u64,
        message: String,
        ok: bool,
    },
}
