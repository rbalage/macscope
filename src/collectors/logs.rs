use serde::Serialize;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::thread;

use crate::event::AppEvent;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum LogLevel {
    Error,
    Default,
    Info,
    Debug,
}

impl LogLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Default => "default",
            Self::Info => "info",
            Self::Debug => "debug",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Default => "DEFAULT",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Error => Self::Default,
            Self::Default => Self::Info,
            Self::Info => Self::Debug,
            Self::Debug => Self::Error,
        }
    }

    pub fn from_name(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "default" => Self::Default,
            "info" => Self::Info,
            "debug" => Self::Debug,
            _ => Self::Error,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct LogLine {
    pub level: String,
    pub text: String,
}

pub struct LogConfig {
    pub level: LogLevel,
    pub predicate: String,
}

/// Starts `log stream` in its own process group. Returns the PID so the caller
/// can terminate the stream later.
pub fn spawn_stream(config: &LogConfig, generation: u64, tx: Sender<AppEvent>) -> Option<u32> {
    let mut command = Command::new("log");
    command
        .args([
            "stream",
            "--style",
            "compact",
            "--level",
            config.level.as_str(),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if !config.predicate.trim().is_empty() {
        command.args(["--predicate", config.predicate.trim()]);
    }
    command.process_group(0);

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(err) => {
            let _ = tx.send(AppEvent::LogStatus {
                generation,
                message: format!("log stream start failed: {err}"),
                ok: false,
            });
            return None;
        }
    };

    let pid = child.id();
    thread::spawn(move || {
        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                let Ok(line) = line else { break };
                if line.trim().is_empty() {
                    continue;
                }
                let level = detect_level(&line).to_string();
                let line = if line.chars().count() > 4096 {
                    line.chars().take(4096).collect::<String>()
                } else {
                    line
                };
                if tx
                    .send(AppEvent::Log {
                        generation,
                        line: LogLine { level, text: line },
                    })
                    .is_err()
                {
                    break;
                }
            }
        }

        let mut stderr_text = String::new();
        if let Some(mut stderr) = child.stderr.take() {
            let _ = stderr.read_to_string(&mut stderr_text);
        }
        let _ = child.wait();
        let message = if stderr_text.trim().is_empty() {
            "log stream stopped".to_string()
        } else {
            stderr_text
                .lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("log stream stopped")
                .to_string()
        };
        let ok = message.contains("stopped");
        let _ = tx.send(AppEvent::LogStatus {
            generation,
            message,
            ok,
        });
    });

    Some(pid)
}

pub fn detect_level(line: &str) -> &'static str {
    // `log stream --style compact` abbreviates the message type: Df/Er/Fa/In/Db.
    if let Some(token) = line.split_whitespace().nth(2) {
        match token {
            "Er" => return "ERROR",
            "Fa" => return "FAULT",
            "Db" => return "DEBUG",
            "In" => return "INFO",
            "Df" => return "DEFAULT",
            "A" => return "INFO",
            _ => {}
        }
    }
    if line.contains(" Error ") {
        "ERROR"
    } else if line.contains(" Fault ") {
        "FAULT"
    } else if line.contains(" Debug ") {
        "DEBUG"
    } else if line.contains(" Info ") {
        "INFO"
    } else if line.contains(" Default ") {
        "DEFAULT"
    } else {
        "LOG"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_cycle() {
        assert_eq!(LogLevel::Error.next(), LogLevel::Default);
        assert_eq!(LogLevel::Debug.next(), LogLevel::Error);
    }

    #[test]
    fn detects_levels() {
        assert_eq!(
            detect_level("2026-12-02 10:00:00.000000+0100 0x1 Default 0x0 1 0x0 kernel[0]: hi"),
            "DEFAULT"
        );
        assert_eq!(
            detect_level("2026-12-02 10:00:00.000000+0100 0x1 Error 0x0 1 0x0 app[2]: boom"),
            "ERROR"
        );
        assert_eq!(
            detect_level("2026-12-02 19:34:16.739 Df kernel[0:a33e] (CoreAnalyticsFamily) hi"),
            "DEFAULT"
        );
        assert_eq!(
            detect_level("2026-12-02 19:34:16.739 Er app[42] boom"),
            "ERROR"
        );
    }
}
