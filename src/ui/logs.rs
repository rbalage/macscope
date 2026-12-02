use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::format;
use crate::theme::Theme;
use crate::ui::widgets;

pub fn draw(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = &app.theme;
    let paused = app.logs.paused;
    let predicate = if app.logs.predicate.is_empty() {
        "all".to_string()
    } else {
        format::truncate(&app.logs.predicate, 40)
    };
    let title = format!(
        "Logs · {} · {} lines · predicate: {}",
        app.logs.level.label(),
        app.logs.lines.len(),
        predicate
    );
    let badge = if paused {
        Some(("PAUSED", theme.warn))
    } else {
        None
    };
    let block = if let Some((text, color)) = badge {
        widgets::panel_badge(theme, title, text.to_string())
            .border_style(Style::default().fg(color))
    } else {
        widgets::panel_badge(theme, title, "live")
    };
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 || inner.width == 0 {
        return;
    }

    if app.logs.lines.is_empty() {
        let lines = vec![
            Line::from(Span::styled(
                format!("log stream: {}", app.logs.status),
                Style::default().fg(theme.warn),
            )),
            Line::from(""),
            Line::from(vec![
                widgets::keycap(theme, "l"),
                Span::styled(
                    "  szint váltása (error → default → info → debug)",
                    Style::default().fg(theme.dim),
                ),
            ]),
            Line::from(vec![
                widgets::keycap(theme, "f"),
                Span::styled(
                    "  predicate, pl. process == \"WindowServer\"",
                    Style::default().fg(theme.dim),
                ),
            ]),
            Line::from(vec![
                widgets::keycap(theme, "space"),
                Span::styled("  pause / follow", Style::default().fg(theme.dim)),
            ]),
        ];
        frame.render_widget(Paragraph::new(lines), inner);
        return;
    }

    let height = inner.height as usize;
    let total = app.logs.lines.len();
    let scroll = app.logs.scroll.min(total.saturating_sub(1));
    let end = total.saturating_sub(scroll);
    let start = end.saturating_sub(height);

    let lines: Vec<Line> = app.logs.lines[start..end]
        .iter()
        .map(|log| format_line(theme, log, inner.width as usize))
        .collect();

    frame.render_widget(Paragraph::new(lines), inner);
}

fn format_line(
    theme: &Theme,
    log: &crate::collectors::logs::LogLine,
    width: usize,
) -> Line<'static> {
    if let Some((_date, time, kind, process, message)) = parse_compact(&log.text) {
        let (label, color) = level_style(theme, kind);
        let badge = Span::styled(
            format!(" {} ", format::pad(label, 7)),
            Style::default()
                .fg(if color == theme.dim {
                    theme.fg
                } else {
                    theme.bg
                })
                .bg(color)
                .add_modifier(Modifier::BOLD),
        );
        // Keep the date out of the line but use the time as a compact anchor.
        let timestamp = format::truncate(time, 12);
        let used = 1 + 9 + 1 + 13 + 1 + 20 + 1;
        let message_width = width.saturating_sub(used);
        Line::from(vec![
            badge,
            Span::raw(" "),
            Span::styled(timestamp, Style::default().fg(theme.dim)),
            Span::raw(" "),
            Span::styled(
                format!("{:<18}", format::truncate(process, 18)),
                Style::default().fg(theme.net_rx),
            ),
            Span::raw(" "),
            Span::styled(
                format::truncate(message, message_width),
                Style::default().fg(theme.fg),
            ),
        ])
        .style(Style::default().bg(theme.panel_bg()))
    } else {
        let (label, color) = level_style(theme, &log.level);
        if label.is_empty() {
            Line::from(Span::styled(
                format::truncate(&log.text, width.saturating_sub(9)),
                Style::default().fg(theme.dim),
            ))
            .style(Style::default().bg(theme.panel_bg()))
        } else {
            Line::from(vec![
                Span::styled(
                    format!(" {} ", format::pad(label, 7)),
                    Style::default()
                        .fg(if color == theme.dim {
                            theme.fg
                        } else {
                            theme.bg
                        })
                        .bg(color)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(" "),
                Span::styled(
                    format::truncate(&log.text, width.saturating_sub(10)),
                    Style::default().fg(theme.dim),
                ),
            ])
            .style(Style::default().bg(theme.panel_bg()))
        }
    }
}

fn parse_compact(text: &str) -> Option<(&str, &str, &str, &str, &str)> {
    let text = text.trim_start();
    let mut parts = text.splitn(5, ' ');
    let date = parts.next()?;
    let time = parts.next()?;
    let kind = parts.next()?;
    let process = parts.next()?;
    let message = parts.next().unwrap_or("");
    let looks_like_date =
        date.len() == 10 && date.as_bytes().get(4) == Some(&b'-') && date.starts_with("20");
    let looks_like_time = time.contains(':') && time.len() >= 8;
    let known_kind = matches!(kind, "Df" | "Er" | "Fa" | "In" | "Db" | "A");
    if looks_like_date && looks_like_time && known_kind {
        Some((date, time, kind, process, message))
    } else {
        None
    }
}

fn level_style(theme: &Theme, code: &str) -> (&'static str, ratatui::style::Color) {
    match code {
        "Er" | "ERROR" => ("ERROR", theme.crit),
        "Fa" | "FAULT" => ("FAULT", theme.crit),
        "In" | "INFO" | "A" => ("INFO", theme.accent),
        "Db" | "DEBUG" => ("DEBUG", theme.dim),
        "Df" | "DEFAULT" => ("DEFAULT", theme.key_bg()),
        "LOG" => ("", theme.dim),
        _ => ("LOG", theme.key_bg()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_compact_fields() {
        let parsed =
            parse_compact("2026-12-02 19:35:46.979 Df kernel[0:56508] [com.apple.xnu] hello")
                .unwrap();
        assert_eq!(parsed.0, "2026-12-02");
        assert_eq!(parsed.2, "Df");
        assert_eq!(parsed.3, "kernel[0:56508]");
        assert_eq!(parsed.4, "[com.apple.xnu] hello");
    }

    #[test]
    fn rejects_continuation_lines() {
        assert!(parse_compact("just a continuation line").is_none());
    }
}
