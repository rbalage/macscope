use serde::Serialize;
use std::process::Command;

#[derive(Debug, Clone, Default, Serialize)]
pub struct LaunchdService {
    pub pid: Option<u32>,
    pub status: i32,
    pub label: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct BrewService {
    pub name: String,
    pub status: String,
    pub user: String,
    pub file: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ServicesData {
    pub launchd: Vec<LaunchdService>,
    pub brew: Vec<BrewService>,
    pub launchd_error: Option<String>,
    pub brew_error: Option<String>,
}

pub fn sample() -> ServicesData {
    let mut data = ServicesData::default();

    match Command::new("launchctl").arg("list").output() {
        Ok(output) if output.status.success() => {
            data.launchd = parse_launchctl(&String::from_utf8_lossy(&output.stdout));
        }
        Ok(output) => {
            data.launchd_error = Some(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }
        Err(err) => data.launchd_error = Some(err.to_string()),
    }

    match Command::new("brew")
        .args(["services", "list", "--json"])
        .output()
    {
        Ok(output) if output.status.success() => {
            data.brew = parse_brew(&String::from_utf8_lossy(&output.stdout));
        }
        Ok(output) => {
            data.brew_error = Some(
                String::from_utf8_lossy(&output.stderr)
                    .lines()
                    .next()
                    .unwrap_or("brew services failed")
                    .to_string(),
            );
        }
        Err(err) => data.brew_error = Some(err.to_string()),
    }

    data.launchd
        .sort_by_key(|service| service.label.to_lowercase());
    data.brew.sort_by_key(|service| service.name.to_lowercase());

    data
}

pub fn parse_launchctl(text: &str) -> Vec<LaunchdService> {
    text.lines()
        .skip_while(|line| line.starts_with("PID"))
        .filter_map(|line| {
            let line = line.trim_end();
            if line.trim().is_empty() {
                return None;
            }
            let parts: Vec<&str> = line.split('\t').collect();
            let (pid_text, status_text, label) = if parts.len() >= 3 {
                (parts[0], parts[1], parts[2..].join("\t"))
            } else {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() < 3 {
                    return None;
                }
                (parts[0], parts[1], parts[2..].join(" "))
            };
            let pid = pid_text.trim().parse::<u32>().ok();
            let status = status_text.trim().parse::<i32>().unwrap_or(0);
            Some(LaunchdService {
                pid,
                status,
                label: label.trim().to_string(),
            })
        })
        .collect()
}

pub fn parse_brew(text: &str) -> Vec<BrewService> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let name = item.get("name")?.as_str()?.to_string();
                    Some(BrewService {
                        name,
                        status: item
                            .get("status")
                            .and_then(|v| v.as_str())
                            .unwrap_or("-")
                            .to_string(),
                        user: item
                            .get("user")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        file: item
                            .get("file")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_launchctl_output() {
        let text = "PID\tStatus\tLabel\n-\t0\tcom.apple.SafariHistoryServiceAgent\n7550\t-9\tcom.apple.cloudphotod\n";
        let rows = parse_launchctl(text);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].pid, None);
        assert_eq!(rows[1].pid, Some(7550));
        assert_eq!(rows[1].status, -9);
        assert_eq!(rows[1].label, "com.apple.cloudphotod");
    }

    #[test]
    fn parses_brew_json() {
        let text = r#"[{"name":"colima","status":"started","user":"rbalage","file":"~/Library/LaunchAgents/x.plist"}]"#;
        let rows = parse_brew(text);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "colima");
        assert_eq!(rows[0].status, "started");
    }
}
