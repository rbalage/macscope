use regex::Regex;
use serde::Serialize;
use std::process::Command;
use std::sync::OnceLock;

#[derive(Debug, Clone, Default, Serialize)]
pub struct GpuData {
    pub available: bool,
    pub error: Option<String>,
    pub name: String,
    pub cores: u32,
    pub metal: String,
    pub device_util: f32,
    pub renderer_util: f32,
    pub tiler_util: f32,
    pub mem_in_use: u64,
    pub mem_allocated: u64,
}

/// Reads GPU utilization from IOAccelerator. This works without root on both
/// Apple Silicon and Intel Macs.
pub fn sample() -> GpuData {
    let output = match Command::new("ioreg")
        .args(["-r", "-d", "1", "-c", "IOAccelerator"])
        .output()
    {
        Ok(output) => output,
        Err(err) => {
            return GpuData {
                error: Some(format!("ioreg unavailable: {err}")),
                ..Default::default()
            };
        }
    };

    if !output.status.success() {
        return GpuData {
            error: Some("ioreg failed".into()),
            ..Default::default()
        };
    }

    let text = String::from_utf8_lossy(&output.stdout);
    match parse(&text) {
        Some(mut gpu) => {
            gpu.available = true;
            gpu
        }
        None => GpuData {
            available: false,
            error: Some("no IOAccelerator device found".into()),
            ..Default::default()
        },
    }
}

pub fn parse(text: &str) -> Option<GpuData> {
    if !text.contains("PerformanceStatistics") {
        return None;
    }
    let device = number(text, r#""Device Utilization %"=(\d+)"#)? as f32;
    let renderer = number(text, r#""Renderer Utilization %"=(\d+)"#).unwrap_or(0) as f32;
    let tiler = number(text, r#""Tiler Utilization %"#).unwrap_or(0) as f32;
    let mem_in_use = number(text, r#""In use system memory"=(\d+)"#).unwrap_or(0);
    let mem_allocated = number(text, r#""Alloc system memory"=(\d+)"#).unwrap_or(0);
    let cores = number(text, r#""gpu-core-count" = (\d+)"#).unwrap_or(0) as u32;
    let name = string(text, r#""model" = "([^"]+)""#).unwrap_or_else(|| "GPU".into());
    let metal = string(text, r#""MetalPluginName" = "([^"]+)""#).unwrap_or_default();

    Some(GpuData {
        available: true,
        error: None,
        name,
        cores,
        metal,
        device_util: device,
        renderer_util: renderer,
        tiler_util: tiler,
        mem_in_use,
        mem_allocated,
    })
}

fn number(text: &str, pattern: &str) -> Option<u64> {
    static CACHE: OnceLock<std::sync::Mutex<Vec<(String, Regex)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| std::sync::Mutex::new(Vec::new()));
    let mut guard = cache.lock().ok()?;
    let regex = if let Some((_, re)) = guard.iter().find(|(p, _)| p == pattern) {
        re.clone()
    } else {
        let re = Regex::new(pattern).ok()?;
        guard.push((pattern.to_string(), re.clone()));
        re
    };
    drop(guard);
    regex
        .captures(text)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse().ok())
}

fn string(text: &str, pattern: &str) -> Option<String> {
    Regex::new(pattern)
        .ok()?
        .captures(text)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ioreg() {
        let text = r#"
+-o AGXAcceleratorG13X  <class AGXAcceleratorG13X>
  "gpu-core-count" = 16
  "model" = "Apple M1 Pro"
  "PerformanceStatistics" = {"Device Utilization %"=19,"Renderer Utilization %"=17,"Tiler Utilization %"=18,"Alloc system memory"=1972944896,"In use system memory"=643907584}
"#;
        let gpu = parse(text).expect("gpu");
        assert_eq!(gpu.device_util, 19.0);
        assert_eq!(gpu.renderer_util, 17.0);
        assert_eq!(gpu.cores, 16);
        assert_eq!(gpu.name, "Apple M1 Pro");
        assert_eq!(gpu.mem_in_use, 643_907_584);
    }
}
