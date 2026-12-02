use serde::Serialize;
use std::collections::HashMap;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Default, Serialize)]
pub struct Container {
    pub id: String,
    pub name: String,
    pub image: String,
    pub command: String,
    pub state: String,
    pub status: String,
    pub ports: String,
    pub created: String,
    pub mounts: String,
    pub networks: String,
    pub cpu_pct: f64,
    pub mem_pct: f64,
    pub mem_usage: String,
    pub net_io: String,
    pub block_io: String,
    pub pids: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DockerData {
    pub available: bool,
    pub error: Option<String>,
    pub containers: Vec<Container>,
    pub running: usize,
    pub total: usize,
}

pub fn sample() -> DockerData {
    let ps = match Command::new("docker")
        .args(["ps", "-a", "--no-trunc", "--format", "{{json .}}"])
        .stderr(Stdio::piped())
        .output()
    {
        Ok(output) => output,
        Err(err) => {
            return DockerData {
                error: Some(format!("docker CLI nem található: {err}")),
                ..Default::default()
            };
        }
    };

    if !ps.status.success() {
        let stderr = String::from_utf8_lossy(&ps.stderr).trim().to_string();
        return DockerData {
            error: Some(if stderr.is_empty() {
                "docker daemon nem elérhető".into()
            } else {
                stderr
            }),
            ..Default::default()
        };
    }

    let mut containers: Vec<Container> = String::from_utf8_lossy(&ps.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(parse_container)
        .collect();

    if !containers.is_empty()
        && let Ok(stats) = Command::new("docker")
            .args([
                "stats",
                "--no-stream",
                "--no-trunc",
                "--format",
                "{{json .}}",
            ])
            .stderr(Stdio::null())
            .output()
    {
        let by_id: HashMap<String, serde_json::Value> = String::from_utf8_lossy(&stats.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter_map(|v| {
                let id = value_str(&v, "Container")
                    .or_else(|| value_str(&v, "ID"))
                    .unwrap_or_default();
                (!id.is_empty()).then_some((id, v))
            })
            .collect();

        for container in &mut containers {
            let stat = by_id
                .iter()
                .find(|(id, _)| container.id.starts_with(id.as_str()))
                .map(|(_, v)| v);
            if let Some(stat) = stat {
                container.cpu_pct = value_str(stat, "CPUPerc")
                    .and_then(|v| parse_pct(&v))
                    .unwrap_or(0.0);
                container.mem_pct = value_str(stat, "MemPerc")
                    .and_then(|v| parse_pct(&v))
                    .unwrap_or(0.0);
                container.mem_usage = value_str(stat, "MemUsage").unwrap_or_default();
                container.net_io = value_str(stat, "NetIO").unwrap_or_default();
                container.block_io = value_str(stat, "BlockIO").unwrap_or_default();
                container.pids = value_str(stat, "PIDs").unwrap_or_default();
            }
        }
    }

    containers.sort_by(|a, b| {
        let run_a = a.state == "running";
        let run_b = b.state == "running";
        run_b
            .cmp(&run_a)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    let running = containers.iter().filter(|c| c.state == "running").count();
    let total = containers.len();
    DockerData {
        available: true,
        error: None,
        containers,
        running,
        total,
    }
}

fn parse_container(line: &str) -> Option<Container> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    let id = value_str(&value, "ID")?;
    Some(Container {
        id,
        name: value_str(&value, "Names").unwrap_or_else(|| "?".into()),
        image: value_str(&value, "Image").unwrap_or_default(),
        command: value_str(&value, "Command").unwrap_or_default(),
        state: value_str(&value, "State").unwrap_or_default(),
        status: value_str(&value, "Status").unwrap_or_default(),
        ports: value_str(&value, "Ports").unwrap_or_default(),
        created: value_str(&value, "RunningFor").unwrap_or_default(),
        mounts: value_str(&value, "Mounts").unwrap_or_default(),
        networks: value_str(&value, "Networks").unwrap_or_default(),
        ..Default::default()
    })
}

fn value_str(value: &serde_json::Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

fn parse_pct(text: &str) -> Option<f64> {
    text.trim_end_matches('%').trim().parse().ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockerAction {
    Start,
    Stop,
    Restart,
    Remove,
}

impl DockerAction {
    pub fn verb(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Restart => "restart",
            Self::Remove => "rm -f",
        }
    }
}

/// Fire-and-forget container action. Errors are surfaced by the next poll.
pub fn action(action: DockerAction, id: &str) {
    let id = id.to_string();
    std::thread::spawn(move || {
        let _ = Command::new("docker")
            .args(action.verb().split_whitespace())
            .arg(&id)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ps_line() {
        let line = r#"{"Command":"\"nginx -g\"","ID":"abcdef123456","Image":"nginx:latest","Names":"web","Ports":"0.0.0.0:8080->80/tcp","State":"running","Status":"Up 2 hours","RunningFor":"2 hours ago","Mounts":"","Networks":"bridge"}"#;
        let c = parse_container(line).unwrap();
        assert_eq!(c.name, "web");
        assert_eq!(c.state, "running");
        assert_eq!(c.id, "abcdef123456");
    }

    #[test]
    fn parses_percent() {
        assert_eq!(parse_pct("12.50%"), Some(12.5));
    }
}
