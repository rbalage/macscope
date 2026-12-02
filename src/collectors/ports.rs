use serde::Serialize;
use std::collections::HashSet;
use std::process::Command;

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct PortRow {
    pub proto: String,
    pub port: u16,
    pub address: String,
    pub command: String,
    pub pid: u32,
    pub user: String,
    pub state: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct PortsData {
    pub rows: Vec<PortRow>,
    pub error: Option<String>,
}

pub fn sample() -> PortsData {
    let mut rows = Vec::new();
    let mut errors = Vec::new();

    for (proto, args) in [
        ("TCP", vec!["-nP", "-iTCP", "-sTCP:LISTEN"]),
        ("UDP", vec!["-nP", "-iUDP"]),
    ] {
        match Command::new("lsof").args(&args).output() {
            Ok(output) => {
                // lsof exits 1 when there are no results; that is not an error.
                if !output.status.success() && output.stdout.is_empty() && !output.stderr.is_empty()
                {
                    errors.push(String::from_utf8_lossy(&output.stderr).trim().to_string());
                }
                rows.extend(parse_lsof(&String::from_utf8_lossy(&output.stdout), proto));
            }
            Err(err) => errors.push(err.to_string()),
        }
    }

    let mut seen = HashSet::new();
    rows.retain(|row| seen.insert((row.proto.clone(), row.port, row.address.clone(), row.pid)));
    rows.sort_by(|a, b| {
        a.port
            .cmp(&b.port)
            .then_with(|| a.proto.cmp(&b.proto))
            .then_with(|| a.pid.cmp(&b.pid))
    });

    PortsData {
        rows,
        error: if errors.is_empty() {
            None
        } else {
            Some(errors.join("; "))
        },
    }
}

pub fn parse_lsof(text: &str, proto: &str) -> Vec<PortRow> {
    text.lines()
        .filter(|line| !line.starts_with("COMMAND"))
        .filter_map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 9 {
                return None;
            }
            let command = unescape_lsof(parts[0]);
            let pid = parts[1].parse::<u32>().ok()?;
            let user = unescape_lsof(parts[2]);
            let node = parts[7];
            if node != "TCP" && node != "UDP" {
                return None;
            }
            let name = parts[8];
            if name.contains("->") {
                return None;
            }
            let (address, port) = split_name(name)?;
            let state = parts
                .get(9)
                .map(|s| s.trim_matches(|c| c == '(' || c == ')').to_string())
                .unwrap_or_default();
            Some(PortRow {
                proto: proto.to_string(),
                port,
                address,
                command,
                pid,
                user,
                state,
            })
        })
        .collect()
}

/// lsof escapes spaces (and other bytes) as `\x20`.
fn unescape_lsof(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if i + 3 < bytes.len() && bytes[i] == b'\\' && bytes[i + 1] == b'x' {
            let hex = &text[i + 2..i + 4];
            if let Ok(value) = u8::from_str_radix(hex, 16) {
                out.push(value);
                i += 4;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn split_name(name: &str) -> Option<(String, u16)> {
    let name = name.split_whitespace().next()?;
    let (address, port) = name.rsplit_once(':')?;
    let port = port.parse::<u16>().ok()?;
    let address = address
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_string();
    Some((address, port))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescapes_spaces() {
        assert_eq!(unescape_lsof("Plex\\x20M"), "Plex M");
        assert_eq!(unescape_lsof("plain"), "plain");
    }

    #[test]
    fn parses_lsof_columns() {
        let text = "COMMAND     PID    USER   FD   TYPE             DEVICE SIZE/OFF NODE NAME\nControlCe   953 rbalage    9u  IPv4 0x65cf52ba15819803      0t0  TCP *:7000 (LISTEN)\nrapportd    979 rbalage   12u  IPv6 0x3ca47952bce71f31      0t0  TCP [::1]:57603 (LISTEN)\n";
        let rows = parse_lsof(text, "TCP");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].port, 7000);
        assert_eq!(rows[0].address, "*");
        assert_eq!(rows[0].state, "LISTEN");
        assert_eq!(rows[1].address, "::1");
    }
}
