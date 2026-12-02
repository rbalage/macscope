/// Human readable byte size, binary units.
pub fn bytes(n: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let text = if value >= 100.0 {
        format!("{value:.0}")
    } else if value >= 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    };
    format!("{text} {}", UNITS[unit])
}

/// Byte rate per second, e.g. "12.3 MiB/s".
pub fn rate(bytes_per_sec: f64) -> String {
    format!("{}/s", bytes(bytes_per_sec.max(0.0) as u64))
}

/// Refresh interval, e.g. "250ms", "1s", "1.25s".
pub fn refresh_interval(ms: u64) -> String {
    if ms < 1000 {
        format!("{ms}ms")
    } else {
        let secs = format!("{:.2}", ms as f64 / 1000.0);
        format!("{}s", secs.trim_end_matches('0').trim_end_matches('.'))
    }
}

/// Duration in seconds -> "3d 4h 12m".
pub fn duration(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h {mins}m")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else if mins > 0 {
        format!("{mins}m {}s", secs % 60)
    } else {
        format!("{}s", secs)
    }
}

/// Truncate to a number of characters (not bytes), appending an ellipsis.
pub fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    if max == 0 {
        return String::new();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Truncate from the left, keeping the end of a path visible.
pub fn truncate_left(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    if max == 0 {
        return String::new();
    }
    let skip = text.chars().count().saturating_sub(max.saturating_sub(1));
    let mut out = String::from("…");
    out.extend(text.chars().skip(skip));
    out
}

/// Pad with spaces to at least `width` characters.
pub fn pad(text: &str, width: usize) -> String {
    let mut out = truncate(text, width);
    let len = out.chars().count();
    if len < width {
        out.push_str(&" ".repeat(width - len));
    }
    out
}

/// Format a unix timestamp as YYYY-MM-DD HH:MM.
pub fn datetime_from_unix(ts: u64) -> String {
    use chrono::{Local, TimeZone};
    match Local.timestamp_opt(ts as i64, 0) {
        chrono::LocalResult::Single(dt) => dt.format("%Y-%m-%d %H:%M").to_string(),
        _ => "-".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_intervals() {
        assert_eq!(refresh_interval(250), "250ms");
        assert_eq!(refresh_interval(1000), "1s");
        assert_eq!(refresh_interval(1250), "1.25s");
        assert_eq!(refresh_interval(5000), "5s");
    }

    #[test]
    fn byte_units() {
        assert_eq!(bytes(0), "0.00 B");
        assert_eq!(bytes(1024), "1.00 KiB");
        assert_eq!(bytes(1024 * 1024 * 3), "3.00 MiB");
        assert_eq!(bytes(1024_u64.pow(4) * 2), "2.00 TiB");
    }

    #[test]
    fn durations() {
        assert_eq!(duration(90), "1m 30s");
        assert_eq!(duration(3_700), "1h 1m");
        assert_eq!(duration(90_000), "1d 1h 0m");
    }

    #[test]
    fn left_truncation() {
        assert_eq!(truncate_left("abcdef", 10), "abcdef");
        assert_eq!(truncate_left("abcdef", 4), "…def");
        assert_eq!(truncate_left("abc", 0), "");
    }

    #[test]
    fn truncation() {
        assert_eq!(truncate("hello", 10), "hello");
        assert_eq!(truncate("hello world", 6), "hello…");
        assert_eq!(truncate("abc", 0), "");
    }
}
