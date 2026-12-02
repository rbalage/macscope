mod dashboard;
mod docker;
mod files;
mod gpu;
mod graph;
mod help;
mod logs;
mod ports;
mod processes;
mod sensors;
mod services;
mod widgets;

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Tabs};

use crate::app::{App, Tab};
use crate::theme::Theme;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::default().bg(app.theme.bg).fg(app.theme.fg)),
        area,
    );

    if area.width < 80 || area.height < 24 {
        draw_too_small(frame, area, &app.theme);
        return;
    }

    let [header_area, tabs_area, body_area, footer_area] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);

    draw_header(frame, header_area, app);
    draw_tabs(frame, tabs_area, app);

    match app.tab {
        Tab::Dashboard => dashboard::draw(frame, body_area, app),
        Tab::Processes => processes::draw(frame, body_area, app),
        Tab::Gpu => gpu::draw(frame, body_area, app),
        Tab::Sensors => sensors::draw(frame, body_area, app),
        Tab::Docker => docker::draw(frame, body_area, app),
        Tab::Services => services::draw(frame, body_area, app),
        Tab::Ports => ports::draw(frame, body_area, app),
        Tab::Logs => logs::draw(frame, body_area, app),
        Tab::Files => files::draw(frame, body_area, app),
    }

    draw_footer(frame, footer_area, app);
    help::draw_overlays(frame, body_area, app);
}

fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let host = &app.sys.host;
    let [left, right] =
        Layout::horizontal([Constraint::Min(30), Constraint::Length(26)]).areas(area);

    let pulse = chrono::Local::now().timestamp_millis() / 700 % 2 == 0;
    let mut line1: Vec<Span> = Vec::new();
    if left.width >= 104 {
        line1.push(Span::styled("●", Style::default().fg(theme.crit)));
        line1.push(Span::raw(" "));
        line1.push(Span::styled("●", Style::default().fg(theme.warn)));
        line1.push(Span::raw(" "));
        line1.push(Span::styled("●", Style::default().fg(theme.ok)));
        line1.push(Span::raw("  "));
    }
    line1.push(Span::styled("◆ ", Style::default().fg(theme.accent)));
    line1.extend(gradient_word(theme, "macscope"));
    line1.push(Span::styled(
        format!(" v{} ", env!("CARGO_PKG_VERSION")),
        Style::default().fg(theme.dim).bg(theme.key_bg()),
    ));
    line1.push(Span::raw("  "));
    line1.push(Span::styled(
        host.hostname.clone(),
        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
    ));
    if left.width >= 96 {
        line1.push(Span::styled("  │  ", Style::default().fg(theme.border)));
        line1.push(widgets::soft_pill(
            theme,
            format!("{} {}", host.os, host.arch),
            theme.dim,
        ));
    }

    let load_ratio = if host.logical_cores > 0 {
        host.load1 / host.logical_cores as f64
    } else {
        0.0
    };
    let load_color = if load_ratio > 0.9 {
        theme.crit
    } else if load_ratio > 0.55 {
        theme.warn
    } else {
        theme.ok
    };
    let battery_color = if app.battery.percent <= 20 {
        theme.crit
    } else if app.battery.percent <= 40 {
        theme.warn
    } else {
        theme.ok
    };

    let mut line2: Vec<Span> = vec![
        Span::styled(
            "●",
            Style::default().fg(if pulse { theme.ok } else { theme.dim }),
        ),
        Span::styled(
            " LIVE ",
            Style::default().fg(theme.ok).add_modifier(Modifier::BOLD),
        ),
    ];

    if area.width >= 96 {
        line2.push(widgets::soft_pill(
            theme,
            format!("UP {}", crate::format::duration(host.uptime)),
            theme.dim,
        ));
        line2.push(Span::raw(" "));
    }
    line2.push(widgets::soft_pill(
        theme,
        format!("LOAD {:.2}", host.load1),
        load_color,
    ));
    if area.width >= 96 {
        line2.push(Span::raw(" "));
        line2.push(widgets::soft_pill(
            theme,
            format!(
                "{}C · {}P+{}E",
                host.logical_cores, host.p_cores, host.e_cores
            ),
            theme.accent,
        ));
    }

    if app.battery.present {
        line2.push(Span::raw(" "));
        line2.push(widgets::soft_pill(
            theme,
            format!("BAT {}%", app.battery.percent),
            battery_color,
        ));
    }
    if let Some(power) = app
        .power
        .as_ref()
        .and_then(|p| p.combined_power_mw.or(p.package_power_mw))
    {
        line2.push(Span::raw(" "));
        line2.push(widgets::soft_pill(
            theme,
            format!("PWR {:.1} W", power / 1000.0),
            theme.disk,
        ));
    } else if app.power_error {
        line2.push(Span::raw(" "));
        line2.push(widgets::soft_pill(theme, "PWR N/A", theme.dim));
    }
    if app.paused {
        line2.push(Span::raw(" "));
        line2.push(widgets::soft_pill(theme, "PAUSED", theme.warn));
    }
    if app.power.is_some() {
        line2.push(Span::raw(" "));
        line2.push(widgets::soft_pill(theme, "ROOTLESS", theme.ok));
    }

    frame.render_widget(
        Paragraph::new(vec![Line::from(line1), Line::from(line2)])
            .style(Style::default().fg(theme.fg).bg(theme.header_bg)),
        left,
    );

    let clock = chrono::Local::now();
    let right_text = vec![
        Line::from(Span::styled(
            clock.format("%H:%M:%S").to_string(),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            if area.width < 100 {
                clock.format("%a %d %b").to_string()
            } else {
                let refresh = if app.refresh_ms >= 1000 {
                    format!("{}s", app.refresh_ms / 1000)
                } else {
                    format!("{}ms", app.refresh_ms)
                };
                format!("{} · refresh {refresh}", clock.format("%a %d %b"))
            },
            Style::default().fg(theme.dim),
        )),
    ];
    frame.render_widget(
        Paragraph::new(right_text)
            .alignment(Alignment::Right)
            .style(Style::default().bg(theme.header_bg)),
        right,
    );
}

fn gradient_word(theme: &Theme, text: &str) -> Vec<Span<'static>> {
    let colors = theme.wordmark_colors();
    let chars: Vec<char> = text.chars().collect();
    let last = chars.len().saturating_sub(1).max(1) as f32;
    chars
        .into_iter()
        .enumerate()
        .map(|(index, ch)| {
            let t = index as f32 / last;
            let color = if t < 0.5 {
                Theme::mix(colors[0], colors[1], t * 2.0)
            } else {
                Theme::mix(colors[1], colors[2], (t - 0.5) * 2.0)
            };
            Span::styled(
                ch.to_string(),
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            )
        })
        .collect()
}

fn draw_tabs(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let tiny = area.width < 96;
    let full = area.width >= 150;
    let medium = (108..150).contains(&area.width);
    let titles: Vec<Line> = Tab::ALL
        .iter()
        .enumerate()
        .map(|(index, tab)| {
            let label = if tiny {
                format!(" {} ", index + 1)
            } else if full {
                format!(" {}. {} {} ", index + 1, tab.icon(), tab.title())
            } else if medium {
                format!(" {} {} {} ", index + 1, tab.icon(), tab.short_title())
            } else {
                format!(" {} {} ", index + 1, tab.short_title())
            };
            Line::from(Span::styled(
                label,
                Style::default().fg(theme.dim).bg(theme.panel_bg()),
            ))
        })
        .collect();

    let tabs = Tabs::new(titles)
        .select(app.tab.index())
        .highlight_style(
            Style::default()
                .fg(theme.bg)
                .bg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )
        .divider(Span::styled(" ", Style::default().bg(theme.bg)));
    frame.render_widget(tabs, area);
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let right_width = if area.width < 110 { 30 } else { 42 };
    let [left, right] =
        Layout::horizontal([Constraint::Min(20), Constraint::Length(right_width)]).areas(area);

    let hints: &[(&str, &str)] = if area.width < 118 {
        match app.tab {
            Tab::Processes => &[
                ("↑↓", "move"),
                ("Enter", "open"),
                ("/", "filter"),
                ("K", "kill"),
            ],
            Tab::Logs => &[("space", "pause"), ("l", "level"), ("f", "filter")],
            _ => &[
                ("1-9", "tabs"),
                ("?", "help"),
                ("T", "theme"),
                ("q", "quit"),
            ],
        }
    } else {
        match app.tab {
            Tab::Dashboard => &[
                ("1-9", "tabs"),
                ("p", "pause"),
                ("T", "theme"),
                ("B", "chart bg"),
                ("?", "help"),
            ],
            Tab::Processes => &[
                ("↑↓", "move"),
                ("Enter", "open"),
                ("s", "sort"),
                ("/", "filter"),
                ("K", "kill"),
            ],
            Tab::Gpu => &[
                ("B", "chart bg"),
                ("R", "refresh"),
                ("T", "theme"),
                ("?", "help"),
            ],
            Tab::Sensors => &[("B", "chart bg"), ("R", "refresh"), ("T", "theme")],
            Tab::Docker => &[
                ("↑↓", "move"),
                ("Enter", "details"),
                ("s", "start"),
                ("t", "stop"),
                ("d", "delete"),
            ],
            Tab::Services => &[
                ("↑↓", "move"),
                ("Enter", "info"),
                ("/", "filter"),
                ("a", "Apple"),
            ],
            Tab::Ports => &[
                ("↑↓", "move"),
                ("/", "filter"),
                ("t", "proto"),
                ("K", "kill"),
            ],
            Tab::Logs => &[
                ("space", "pause"),
                ("l", "level"),
                ("f", "predicate"),
                ("c", "clear"),
            ],
            Tab::Files => &[
                ("↑↓", "move"),
                ("Enter", "open"),
                ("⌫", "up"),
                ("d", "path"),
                ("r", "rescan"),
            ],
        }
    };

    let mut spans = vec![Span::raw(" ")];
    for (key, description) in hints {
        spans.push(widgets::keycap(theme, *key));
        spans.push(Span::styled(
            format!(" {description}  "),
            Style::default().fg(theme.dim),
        ));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), left);

    let (text, style) = if let Some(status) = app.status_text() {
        (
            status.to_string(),
            Style::default().fg(theme.warn).add_modifier(Modifier::BOLD),
        )
    } else {
        (
            format!("v{} · theme {} ", env!("CARGO_PKG_VERSION"), theme.name),
            Style::default().fg(theme.dim),
        )
    };
    let mut right_spans = vec![Span::styled(text, style)];
    if app.status_text().is_none() {
        if area.width < 110 {
            right_spans.push(widgets::keycap(theme, "T"));
            right_spans.push(Span::styled("  ", Style::default()));
            right_spans.push(widgets::keycap(theme, "q"));
        } else {
            right_spans.push(widgets::keycap(theme, "T"));
            right_spans.push(Span::styled(" next  ", Style::default().fg(theme.dim)));
            right_spans.push(widgets::keycap(theme, "q"));
            right_spans.push(Span::styled(" quit ", Style::default().fg(theme.dim)));
        }
    }
    frame.render_widget(
        Paragraph::new(Line::from(right_spans))
            .alignment(Alignment::Right)
            .style(Style::default().bg(theme.bg)),
        right,
    );
}

fn draw_too_small(frame: &mut Frame, area: Rect, theme: &Theme) {
    let lines = vec![
        Line::from(Span::styled(
            "◆ macscope",
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!(
                "minimum size: 80x24 (current: {}x{})",
                area.width, area.height
            ),
            Style::default().fg(theme.dim),
        )),
        Line::from(Span::styled(
            "resize the terminal or press q to quit",
            Style::default().fg(theme.dim),
        )),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .style(Style::default().bg(theme.bg).fg(theme.fg)),
        area,
    );
}
