use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};

use crate::format::pad;
use crate::theme::Theme;

pub fn panel(theme: &Theme, title: impl Into<String>) -> Block<'static> {
    panel_colored(theme, title, theme.border)
}

pub fn panel_colored(theme: &Theme, title: impl Into<String>, border: Color) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border))
        .title(Span::styled(
            format!(" {} ", title.into()),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ))
        .style(Style::default().bg(theme.panel_bg()))
}

/// Panel with a small right-aligned badge in the top border, macOS-widget style.
pub fn panel_badge(
    theme: &Theme,
    title: impl Into<String>,
    badge: impl Into<String>,
) -> Block<'static> {
    let badge = badge.into();
    if badge.is_empty() {
        panel(theme, title)
    } else {
        panel_badge_line(
            theme,
            title,
            Line::from(Span::styled(
                format!(" {badge} "),
                Style::default().fg(theme.dim),
            )),
        )
    }
}

/// Panel with a fully styled right-aligned badge (colored rates, counts, …).
pub fn panel_badge_line(
    theme: &Theme,
    title: impl Into<String>,
    badge: Line<'static>,
) -> Block<'static> {
    panel(theme, title).title_top(badge.alignment(Alignment::Right))
}

/// A btop-style meter with a per-cell gradient.
pub fn gradient_meter(
    theme: &Theme,
    label: &str,
    value: &str,
    ratio: f64,
    width: usize,
    start: Color,
    end: Color,
) -> Line<'static> {
    let mut spans = vec![Span::styled(
        format!("{} ", pad(label, 8)),
        Style::default().fg(theme.dim),
    )];
    spans.extend(gradient_bar(theme, ratio, width, start, end));
    spans.push(Span::raw(" "));
    spans.push(Span::styled(
        format!("{value:>9}"),
        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
    ));
    Line::from(spans)
}

/// One horizontal meter cell: the bottom seven eighths are the bar colour and
/// the top eighth is a separator that fades from left to right across the fill.
fn meter_bar(color: Color, index: usize, width: usize) -> Span<'static> {
    let t = if width <= 1 {
        0.0
    } else {
        index as f32 / (width - 1) as f32
    };
    let dark = Theme::mix(color, Color::Rgb(255, 255, 255), 0.16);
    let separator = Theme::mix(dark, color, t);
    Span::styled("▇", Style::default().fg(color).bg(separator))
}

/// Just the colored bar, reusable for tables and custom cards.
pub fn gradient_bar(
    theme: &Theme,
    ratio: f64,
    width: usize,
    start: Color,
    end: Color,
) -> Vec<Span<'static>> {
    let ratio = ratio.clamp(0.0, 1.0);
    let width = width.max(1);
    let filled = (ratio * width as f64).round() as usize;
    let filled = filled.min(width);
    let mut spans = Vec::with_capacity(3);
    for index in 0..filled {
        let t = if width <= 1 {
            0.0
        } else {
            index as f32 / (width - 1) as f32
        };
        spans.push(meter_bar(Theme::mix(start, end, t), index, filled));
    }
    if filled < width {
        spans.push(Span::styled(
            "░".repeat(width - filled),
            Style::default().fg(theme.border),
        ));
    }
    spans
}

/// A single-color bar (used for temperatures and fans).
pub fn solid_bar(theme: &Theme, ratio: f64, width: usize, color: Color) -> Vec<Span<'static>> {
    let filled = (ratio.clamp(0.0, 1.0) * width as f64).round() as usize;
    let filled = filled.min(width);
    let mut spans = Vec::with_capacity(2);
    for index in 0..filled {
        spans.push(meter_bar(color, index, filled));
    }
    if filled < width {
        spans.push(Span::styled(
            "░".repeat(width - filled),
            Style::default().fg(theme.border),
        ));
    }
    spans
}

/// A single-line stacked composition bar. Zero-valued segments are skipped;
/// the last segment absorbs rounding so the bar always spans `width`.
pub fn stacked_bar(segments: &[(u64, Color)], width: usize) -> Vec<Span<'static>> {
    let width = width.max(1);
    let visible: Vec<&(u64, Color)> = segments.iter().filter(|(value, _)| *value > 0).collect();
    let total: u64 = visible.iter().map(|(value, _)| *value).sum();
    if total == 0 || visible.is_empty() {
        return vec![Span::styled(" ".repeat(width), Style::default())];
    }
    let mut spans = Vec::with_capacity(visible.len() + 1);
    let mut used = 0usize;
    for (index, (value, color)) in visible.iter().enumerate() {
        let cells = if index + 1 == visible.len() {
            width.saturating_sub(used)
        } else {
            (((*value as f64 / total as f64) * width as f64).round() as usize).min(width - used)
        };
        if cells > 0 {
            spans.push(Span::styled("█".repeat(cells), Style::default().fg(*color)));
            used += cells;
        }
    }
    if used < width {
        spans.push(Span::styled(
            "█".repeat(width - used),
            Style::default().fg(Color::DarkGray),
        ));
    }
    spans
}

pub fn kv(theme: &Theme, key: &str, value: impl Into<String>) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{} ", pad(key, 12)), Style::default().fg(theme.dim)),
        Span::styled(value.into(), Style::default().fg(theme.fg)),
    ])
}

pub fn section(theme: &Theme, text: impl Into<String>) -> Line<'static> {
    Line::from(Span::styled(
        text.into(),
        Style::default()
            .fg(theme.accent)
            .add_modifier(Modifier::BOLD),
    ))
}

/// A clean btop-style chart surface: explicit clear, a dark/panel background,
/// a left axis with 0/50/100 labels and small ticks at 25/50/75. No dotted
/// background grid is drawn, so the plot stays stable and readable.
pub fn chart_surface(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    bg: Color,
    top: impl Into<String>,
    middle: impl Into<String>,
    bottom: impl Into<String>,
) -> Rect {
    if area.width == 0 || area.height == 0 {
        return area;
    }

    // Explicitly clear the entire chart area (symbols + background). This is
    // what prevents stale dots/braille from a previous frame lingering.
    {
        let buf = frame.buffer_mut();
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                if let Some(cell) = buf.cell_mut(Position::new(x, y)) {
                    cell.set_symbol(" ");
                    cell.set_style(Style::default().bg(bg));
                }
            }
        }
    }
    if area.height < 4 || area.width < 14 {
        return area;
    }

    let top = top.into();
    let middle = middle.into();
    let bottom = bottom.into();
    let show_axis = area.height >= 5 && area.width >= 24;
    let axis_w = if show_axis {
        [
            top.chars().count(),
            middle.chars().count(),
            bottom.chars().count(),
        ]
        .into_iter()
        .max()
        .unwrap_or(1)
        .min(10) as u16
    } else {
        0
    };
    let gap = u16::from(show_axis);
    let plot = Rect {
        x: area.x + axis_w + gap,
        width: area.width.saturating_sub(axis_w + gap),
        ..area
    };
    if plot.width < 8 {
        return area;
    }

    if show_axis {
        let buf = frame.buffer_mut();
        let axis_x = plot.x - 1;
        for y in area.y..area.bottom() {
            if let Some(cell) = buf.cell_mut(Position::new(axis_x, y)) {
                cell.set_symbol("│");
                let style = cell.style().fg(theme.border);
                cell.set_style(style);
            }
        }
        for (index, fraction) in [0.25f32, 0.5, 0.75].iter().enumerate() {
            let y = area.y + (((area.height.saturating_sub(1)) as f32 * fraction).round() as u16);
            if let Some(cell) = buf.cell_mut(Position::new(axis_x, y)) {
                cell.set_symbol("┤");
                let style = cell
                    .style()
                    .fg(if index == 1 { theme.dim } else { theme.border });
                cell.set_style(style);
            }
        }
    }

    if show_axis {
        let style = Style::default().fg(theme.dim).bg(bg);
        let height = area.height as usize;
        let mut lines = vec![Line::from(""); height];
        lines[0] = Line::from(Span::styled(
            format!("{:>width$}", top, width = axis_w as usize),
            style,
        ));
        if height >= 7 {
            lines[height / 2] = Line::from(Span::styled(
                format!("{:>width$}", middle, width = axis_w as usize),
                style,
            ));
        }
        lines[height - 1] = Line::from(Span::styled(
            format!("{:>width$}", bottom, width = axis_w as usize),
            style,
        ));
        frame.render_widget(
            Paragraph::new(lines).style(Style::default().bg(bg)),
            Rect {
                width: axis_w,
                ..area
            },
        );
    }

    plot
}

/// A subtle colored tag with a padded background.
pub fn soft_pill(theme: &Theme, text: impl Into<String>, color: Color) -> Span<'static> {
    Span::styled(
        format!(" {} ", text.into()),
        Style::default().fg(color).bg(theme.tint(color)),
    )
}

/// A strong filled status pill (dark text on a colored background).
pub fn status_pill(theme: &Theme, text: impl Into<String>, color: Color) -> Span<'static> {
    Span::styled(
        format!(" {} ", text.into()),
        Style::default()
            .fg(theme.bg)
            .bg(color)
            .add_modifier(Modifier::BOLD),
    )
}

pub fn keycap(theme: &Theme, key: impl Into<String>) -> Span<'static> {
    Span::styled(
        format!(" {} ", key.into()),
        Style::default()
            .fg(theme.fg)
            .bg(theme.key_bg())
            .add_modifier(Modifier::BOLD),
    )
}

pub fn value_color(theme: &Theme, percent: f64) -> Color {
    if percent >= 85.0 {
        theme.crit
    } else if percent >= 60.0 {
        theme.warn
    } else {
        theme.ok
    }
}

pub fn usage_color(theme: &Theme, percent: f64) -> Color {
    if percent >= 90.0 {
        theme.crit
    } else if percent >= 75.0 {
        theme.warn
    } else {
        theme.accent
    }
}

pub fn centered(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}

pub fn fixed_centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect {
        x: area.x + (area.width.saturating_sub(width)) / 2,
        y: area.y + (area.height.saturating_sub(height)) / 2,
        width,
        height,
    }
}

pub fn temperature_color(theme: &Theme, celsius: f32) -> Color {
    if celsius >= 90.0 {
        theme.crit
    } else if celsius >= 75.0 {
        theme.warn
    } else {
        theme.ok
    }
}

/// Stable stepped rate scale for network/disk axes. It only changes when a
/// new peak crosses a tier, so the graph does not rescale on every tick.
pub fn rate_scale(value: u64) -> u64 {
    const STEPS: [u64; 10] = [
        64 * 1024,
        256 * 1024,
        1024 * 1024,
        4 * 1024 * 1024,
        16 * 1024 * 1024,
        64 * 1024 * 1024,
        256 * 1024 * 1024,
        1024 * 1024 * 1024,
        4 * 1024 * 1024 * 1024,
        16 * 1024 * 1024 * 1024,
    ];
    let target = value.max(1).saturating_mul(3) / 2;
    STEPS
        .iter()
        .copied()
        .find(|step| *step >= target)
        .unwrap_or(*STEPS.last().unwrap())
}

/// Round a byte rate up to a readable graph maximum.
pub fn nice_max(value: u64) -> u64 {
    if value == 0 {
        return 1;
    }
    let value = value as f64;
    let exponent = 10f64.powf(value.log10().floor());
    let fraction = value / exponent;
    let nice = if fraction <= 1.0 {
        1.0
    } else if fraction <= 2.0 {
        2.0
    } else if fraction <= 5.0 {
        5.0
    } else {
        10.0
    };
    (nice * exponent).max(1.0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_scales_in_stable_steps() {
        assert_eq!(rate_scale(0), 64 * 1024);
        assert_eq!(rate_scale(20 * 1024), 64 * 1024);
        assert_eq!(rate_scale(100 * 1024), 256 * 1024);
        assert_eq!(rate_scale(6 * 1024 * 1024), 16 * 1024 * 1024);
    }

    #[test]
    fn rounds_nice_max() {
        assert_eq!(nice_max(0), 1);
        assert_eq!(nice_max(18_000), 20_000);
        assert_eq!(nice_max(6_200_000), 10_000_000);
    }
}
