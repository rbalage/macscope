use serde::Serialize;
use std::process::Command;

#[derive(Debug, Clone, Default, Serialize)]
pub struct BatteryData {
    pub present: bool,
    pub percent: u8,
    pub source: String,
    pub state: String,
    pub charging: bool,
    pub time_remaining: Option<String>,
    pub error: Option<String>,
}

pub fn sample() -> BatteryData {
    let output = match Command::new("pmset").args(["-g", "batt"]).output() {
        Ok(output) => output,
        Err(err) => {
            return BatteryData {
                error: Some(err.to_string()),
                ..Default::default()
            };
        }
    };
    parse(&String::from_utf8_lossy(&output.stdout))
}

pub fn parse(text: &str) -> BatteryData {
    let mut data = BatteryData::default();
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("Now drawing from '") {
            data.source = rest.trim_end_matches('\'').to_string();
        }
        if line.starts_with('-') && line.contains('%') {
            data.present = true;
            if let Some(pct_pos) = line.find('%') {
                let digits: String = line[..pct_pos]
                    .chars()
                    .rev()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                data.percent = digits.parse().unwrap_or(0);
            }
            let state_part = line.split(';').nth(1).map(str::trim).unwrap_or("");
            let extra = line
                .split(';')
                .nth(2)
                .map(str::trim)
                .map(|s| s.split(" present:").next().unwrap_or(s).trim())
                .unwrap_or("");
            data.state = if extra.is_empty() {
                state_part.to_string()
            } else {
                format!("{state_part}, {extra}")
            };
            data.charging = state_part.eq_ignore_ascii_case("charging");
            if let Some(pos) = line.find(" remaining") {
                let start = line[..pos].rfind(|c: char| !c.is_ascii_digit() && c != ':');
                if let Some(start) = start {
                    let candidate = line[start + 1..pos].trim();
                    if candidate.contains(':') {
                        data.time_remaining = Some(candidate.to_string());
                    }
                }
            }
        }
    }
    if data.source.is_empty() {
        data.source = if data.charging {
            "AC Power".into()
        } else {
            "Unknown".into()
        };
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ac() {
        let text = "Now drawing from 'AC Power'\n -InternalBattery-0 (id=42467427)\t80%; AC attached; not charging present: true\n";
        let b = parse(text);
        assert!(b.present);
        assert_eq!(b.percent, 80);
        assert_eq!(b.source, "AC Power");
        assert!(!b.charging);
    }

    #[test]
    fn parses_discharge() {
        let text = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1)\t66%; discharging; 3:21 remaining present: true\n";
        let b = parse(text);
        assert_eq!(b.percent, 66);
        assert_eq!(b.time_remaining.as_deref(), Some("3:21"));
        assert_eq!(b.source, "Battery Power");
    }
}
