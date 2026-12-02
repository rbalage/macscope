use macmon::{Metrics, Sampler};
use serde::Serialize;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// One rootless power sample, sourced from the `macmon` crate (IOReport/SMC/IOHID).
#[derive(Debug, Clone, Default, Serialize)]
pub struct PowerSample {
    pub cpu_power_mw: Option<f64>,
    pub gpu_power_mw: Option<f64>,
    pub ane_power_mw: Option<f64>,
    pub combined_power_mw: Option<f64>,
    pub package_power_mw: Option<f64>,
    pub e_freq_mhz: Option<f64>,
    pub p_freq_mhz: Option<f64>,
    pub gpu_freq_mhz: Option<f64>,
    pub ane_freq_mhz: Option<f64>,
    pub gpu_active_pct: Option<f64>,
    pub ane_active_pct: Option<f64>,
    pub cpu_active_pct: Option<f64>,
    pub thermal_pressure: Option<String>,
    pub temperatures: Vec<(String, f64)>,
    pub fans_rpm: Vec<u32>,
}

pub enum PowerUpdate {
    Sample(Box<PowerSample>),
    Status { message: String, ok: bool },
}

/// A background sampler. It runs entirely in userspace: no sudo, no powermetrics,
/// no password prompt.
pub struct PowerSampler {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl PowerSampler {
    pub fn start<F>(on_update: F) -> Self
    where
        F: FnMut(PowerUpdate) + Send + 'static,
    {
        let stop = Arc::new(AtomicBool::new(false));
        let handle = {
            let stop = Arc::clone(&stop);
            thread::Builder::new()
                .name("macmon-power".into())
                .spawn(move || run(on_update, stop))
                .ok()
        };
        Self { stop, handle }
    }
}

impl Drop for PowerSampler {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn run<F>(mut on_update: F, stop: Arc<AtomicBool>)
where
    F: FnMut(PowerUpdate) + Send + 'static,
{
    let mut sampler = match Sampler::new() {
        Ok(sampler) => sampler,
        Err(err) => {
            on_update(PowerUpdate::Status {
                message: format!("rootless power unavailable: {err}"),
                ok: false,
            });
            return;
        }
    };
    on_update(PowerUpdate::Status {
        message: "rootless power active (macmon)".into(),
        ok: true,
    });

    loop {
        // Responsive shutdown: sleep in small chunks, then take a sample.
        for _ in 0..10 {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
        if stop.load(Ordering::Relaxed) {
            return;
        }
        match sampler.get_metrics_now() {
            Ok(metrics) => on_update(PowerUpdate::Sample(Box::new(convert(metrics)))),
            Err(err) => {
                on_update(PowerUpdate::Status {
                    message: format!("macmon error: {err}"),
                    ok: false,
                });
                return;
            }
        }
    }
}

/// One-shot sample used by `--dump` diagnostics.
pub fn sample_once(interval_ms: u32) -> Result<PowerSample, String> {
    let mut sampler = Sampler::new().map_err(|err| err.to_string())?;
    let metrics = sampler
        .get_metrics(interval_ms)
        .map_err(|err| err.to_string())?;
    Ok(convert(metrics))
}

fn convert(metrics: Metrics) -> PowerSample {
    let e_tier = metrics
        .cpu_tiers
        .iter()
        .find(|tier| tier.label == "E")
        .or_else(|| metrics.cpu_tiers.first());
    let p_tier = metrics
        .cpu_tiers
        .iter()
        .find(|tier| tier.label == "P")
        .or_else(|| metrics.cpu_tiers.last());

    let mut temperatures = Vec::new();
    if let Some(temp) = metrics.temp.cpu_temp_avg {
        temperatures.push(("CPU avg".to_string(), temp as f64));
    }
    if let Some(temp) = metrics.temp.gpu_temp_avg {
        temperatures.push(("GPU avg".to_string(), temp as f64));
    }

    PowerSample {
        cpu_power_mw: Some(metrics.cpu_power as f64 * 1000.0),
        gpu_power_mw: Some(metrics.gpu_power as f64 * 1000.0),
        ane_power_mw: Some(metrics.ane_power as f64 * 1000.0),
        combined_power_mw: Some(metrics.chip_power as f64 * 1000.0),
        package_power_mw: (metrics.sys_power > 0.0).then_some(metrics.sys_power as f64 * 1000.0),
        e_freq_mhz: e_tier.map(|tier| tier.freq_mhz as f64),
        p_freq_mhz: p_tier.map(|tier| tier.freq_mhz as f64),
        gpu_freq_mhz: (metrics.gpu_freq_mhz > 0).then_some(metrics.gpu_freq_mhz as f64),
        ane_freq_mhz: None,
        gpu_active_pct: Some(metrics.gpu_active_ratio as f64 * 100.0),
        ane_active_pct: None,
        cpu_active_pct: Some(metrics.cpu_active_ratio as f64 * 100.0),
        thermal_pressure: None,
        temperatures,
        fans_rpm: metrics.fans.iter().map(|fan| fan.rpm).collect(),
    }
}
