use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Clear, Paragraph, Wrap};

use crate::app::{App, ConfirmAction, Modal};
use crate::collectors::docker::Container;
use crate::collectors::services::LaunchdService;
use crate::collectors::system::ProcRow;
use crate::format;
use crate::theme::Theme;
use crate::ui::widgets;

pub fn draw_overlays(frame: &mut Frame, area: Rect, app: &App) {
    if let Some(input) = &app.input {
        draw_input(frame, area, app, &input.prompt, &input.value);
    }
    if let Some(modal) = &app.modal {
        match modal {
            Modal::Help => draw_help(frame, area, app),
            Modal::ProcessDetail(process) => draw_process_detail(frame, area, app, process),
            Modal::ContainerDetail(container) => draw_container_detail(frame, area, app, container),
            Modal::ServiceDetail(service) => draw_service_detail(frame, area, app, service),
            Modal::Confirm {
                title,
                message,
                action,
            } => draw_confirm(frame, area, app, title, message, action),
        }
    }
}

fn draw_input(frame: &mut Frame, area: Rect, app: &App, prompt: &str, value: &str) {
    let theme = &app.theme;
    let width = area.width.saturating_sub(8).min(96);
    let rect = Rect {
        x: area.x + (area.width.saturating_sub(width)) / 2,
        y: area.y + area.height.saturating_sub(5),
        width,
        height: 3,
    };
    frame.render_widget(Clear, rect);
    let inner_width = width.saturating_sub(4) as usize;
    let text = format!(
        "{}: {}▏",
        prompt,
        format::truncate(
            value,
            inner_width.saturating_sub(prompt.chars().count() + 3)
        )
    );
    frame.render_widget(
        Paragraph::new(text)
            .block(widgets::panel_colored(theme, prompt, theme.accent))
            .style(Style::default().fg(theme.fg).bg(theme.panel_bg())),
        rect,
    );
}

fn draw_help(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let rect = widgets::centered(area, 92, 90);
    frame.render_widget(Clear, rect);
    let block = widgets::panel(theme, "Help · ? / Esc bezárás");
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    if inner.height < 8 {
        return;
    }

    if inner.width < 104 || inner.height < 30 {
        draw_help_compact(frame, inner, app);
        return;
    }

    let [brand_area, columns_area, themes_area] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(0),
        Constraint::Length(2),
    ])
    .areas(inner);

    // Gradient wordmark and tagline.
    let mut brand = vec![Span::styled("◆ ", Style::default().fg(theme.accent))];
    brand.extend(gradient_word(theme, "macscope"));
    brand.push(Span::styled(
        format!(
            "  v{}  ·  all-in-one macOS monitor",
            env!("CARGO_PKG_VERSION")
        ),
        Style::default().fg(theme.dim),
    ));
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(brand),
            Line::from(Span::styled(
                "T abszolút minden panelen témát vált · ? mindig ide hoz vissza",
                Style::default().fg(theme.dim),
            )),
        ]),
        brand_area,
    );

    let [left, right] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(columns_area);

    let left_lines = vec![
        section(theme, "GLOBAL"),
        key(theme, "1-9 / Tab", "tab váltás"),
        key(theme, "p / R", "pause / azonnali frissítés"),
        key(theme, "T", "téma váltás (Sonoma, Sequoia, …)"),
        key(theme, "B", "chart háttér: panel / terminal / subtle / dark"),
        key(theme, "? / q", "help / kilépés"),
        Line::from(""),
        section(theme, "PROCESSES"),
        key(theme, "↑↓ / j k", "kiválasztás"),
        key(theme, "Enter", "processz részletek"),
        key(theme, "s / o", "rendezés / irány"),
        key(theme, "/ vagy f", "szűrő"),
        key(theme, "x", "szűrő törlése"),
        key(theme, "K", "kill (y = TERM, x = KILL)"),
        Line::from(""),
        section(theme, "DOCKER"),
        key(theme, "↑↓ / Enter", "kiválasztás / részletek"),
        key(theme, "s t r d", "start / stop / restart / delete"),
    ];

    let right_lines = vec![
        section(theme, "SERVICES"),
        key(theme, "↑↓ / Enter", "kiválasztás / részletek"),
        key(theme, "/ / a", "szűrő / Apple szolgáltatások"),
        Line::from(""),
        section(theme, "PORTS"),
        key(theme, "↑↓", "kiválasztás"),
        key(theme, "/ / t", "szűrő / TCP-UDP"),
        key(theme, "K", "process kill"),
        Line::from(""),
        section(theme, "LOGS"),
        key(theme, "space", "pause / follow"),
        key(theme, "l / c", "szint / törlés"),
        key(theme, "f", "predicate szerkesztése"),
        key(theme, "j k / G", "scroll / follow"),
        Line::from(""),
        section(theme, "FILES"),
        key(theme, "↑↓ / Enter", "kiválasztás / belépés"),
        key(theme, "⌫ / d", "szülő könyvtár / útvonal"),
        key(theme, "r", "újraszkennelés (du)"),
        Line::from(""),
        section(theme, "SENSORS / GPU"),
        key(theme, "R", "frissítés"),
        Line::from(Span::styled(
            "  Power/ANE/fan: rootless macmon, nincs sudo.",
            Style::default().fg(theme.dim),
        )),
    ];

    frame.render_widget(Paragraph::new(Text::from(left_lines)), left);
    frame.render_widget(Paragraph::new(Text::from(right_lines)), right);

    let mut theme_line = vec![Span::styled("THEMES  ", Style::default().fg(theme.dim))];
    for name in Theme::NAMES {
        let accent = Theme::by_name(name).accent;
        let active = *name == theme.name;
        theme_line.push(Span::styled(
            "■ ",
            Style::default().fg(accent).add_modifier(if active {
                Modifier::BOLD
            } else {
                Modifier::empty()
            }),
        ));
        theme_line.push(Span::styled(
            format!("{name}  "),
            Style::default()
                .fg(if active { theme.fg } else { theme.dim })
                .add_modifier(if active {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        ));
    }
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(theme_line),
            Line::from(Span::styled(
                "A CPU, memória, disk, hálózat, processzek, GPU, battery és PMU szenzorok root nélkül működnek.",
                Style::default().fg(theme.dim),
            )),
        ])
        .alignment(Alignment::Left),
        themes_area,
    );
}

fn draw_help_compact(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let [brand_area, body, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);

    let mut brand = vec![Span::styled("◆ ", Style::default().fg(theme.accent))];
    brand.extend(gradient_word(theme, "macscope"));
    brand.push(Span::styled(
        format!("  v{}", env!("CARGO_PKG_VERSION")),
        Style::default().fg(theme.dim),
    ));
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(brand),
            Line::from(Span::styled(
                "compact help · resize to ~110×40 for the full keymap",
                Style::default().fg(theme.dim),
            )),
        ]),
        brand_area,
    );

    let key = |keys: &'static str, description: &'static str| -> Line<'static> {
        Line::from(vec![
            Span::styled(
                format!("{keys:<10}"),
                Style::default().fg(theme.warn).add_modifier(Modifier::BOLD),
            ),
            Span::styled(description, Style::default().fg(theme.fg)),
        ])
    };
    let lines = vec![
        section(theme, "GENERAL"),
        key("1-9/Tab", "tabs · p pause · T theme · q quit"),
        key("R", "refresh · ? help"),
        key("B", "chart background: panel/terminal/subtle/dark"),
        section(theme, "PANELS"),
        key("↑↓ Enter", "select / details · K kill · s/o sort"),
        key("/", "filter · Docker: s t r d · Ports: t"),
        key("space l f", "Logs: pause · level · predicate"),
        key("↑↓ Enter", "Files: select / open · ⌫ up · d path"),
        section(theme, "ROOTLESS POWER"),
        key("macmon", "CPU/GPU/ANE W, fan, temp · nincs sudo"),
    ];
    frame.render_widget(Paragraph::new(lines), body);

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                format!("theme: {}  ", theme.name),
                Style::default().fg(theme.dim),
            ),
            Span::styled(
                "T",
                Style::default().fg(theme.warn).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" next · ", Style::default().fg(theme.dim)),
            Span::styled(
                "Esc",
                Style::default().fg(theme.warn).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" close", Style::default().fg(theme.dim)),
        ])),
        footer,
    );
}

fn draw_confirm(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    title: &str,
    message: &str,
    action: &ConfirmAction,
) {
    let theme = &app.theme;
    let rect = widgets::fixed_centered(area, 76, 9);
    frame.render_widget(Clear, rect);
    let block = widgets::panel_colored(theme, title, theme.crit);
    let inner = block.inner(rect);
    frame.render_widget(block, rect);

    let primary = match action {
        ConfirmAction::KillProcess { .. } => "SIGTERM",
        ConfirmAction::DockerStop { .. } => "leállítás",
        ConfirmAction::DockerRemove { .. } => "végleges törlés",
    };
    let lines = vec![
        Line::from(Span::styled(
            format::truncate(message, 70),
            Style::default().fg(theme.fg),
        )),
        Line::from(""),
        Line::from(vec![
            widgets::keycap(theme, "y"),
            Span::styled(
                format!("  {primary}"),
                Style::default().fg(theme.warn).add_modifier(Modifier::BOLD),
            ),
            if matches!(action, ConfirmAction::KillProcess { .. }) {
                Span::styled("     ", Style::default())
            } else {
                Span::raw("")
            },
            if matches!(action, ConfirmAction::KillProcess { .. }) {
                widgets::keycap(theme, "x")
            } else {
                Span::raw("")
            },
            if matches!(action, ConfirmAction::KillProcess { .. }) {
                Span::styled("  SIGKILL", Style::default().fg(theme.crit))
            } else {
                Span::raw("")
            },
        ]),
        Line::from(vec![
            widgets::keycap(theme, "Esc"),
            Span::styled("  mégsem", Style::default().fg(theme.dim)),
        ]),
    ];
    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_process_detail(frame: &mut Frame, area: Rect, app: &App, process: &ProcRow) {
    let theme = &app.theme;
    let lines = vec![
        widgets::kv(theme, "PID", process.pid.to_string()),
        widgets::kv(
            theme,
            "PPID",
            process
                .ppid
                .map(|p| p.to_string())
                .unwrap_or_else(|| "-".into()),
        ),
        widgets::kv(theme, "User", process.user.clone()),
        widgets::kv(theme, "Status", process.status.clone()),
        widgets::kv(theme, "CPU", format!("{:.1}%", process.cpu)),
        widgets::kv(theme, "Memory", format!("{:.1}%", process.mem_pct)),
        widgets::kv(theme, "RSS", format::bytes(process.rss)),
        widgets::kv(theme, "Virtual", format::bytes(process.vsz)),
        widgets::kv(
            theme,
            "Started",
            format::datetime_from_unix(process.start_time),
        ),
        widgets::kv(theme, "Runtime", format::duration(process.run_time)),
        Line::from(""),
        widgets::section(theme, "Command"),
        Line::from(Span::styled(
            process.cmd.clone(),
            Style::default().fg(theme.fg),
        )),
    ];
    draw_detail(
        frame,
        area,
        app,
        &format!("Process · {}", process.name),
        lines,
    );
}

fn draw_container_detail(frame: &mut Frame, area: Rect, app: &App, container: &Container) {
    let theme = &app.theme;
    let short_id = &container.id[..container.id.len().min(12)];
    let lines = vec![
        widgets::kv(theme, "Name", container.name.clone()),
        widgets::kv(theme, "ID", short_id),
        widgets::kv(theme, "Image", container.image.clone()),
        widgets::kv(theme, "State", container.state.clone()),
        widgets::kv(theme, "Status", container.status.clone()),
        widgets::kv(theme, "Created", container.created.clone()),
        widgets::kv(theme, "CPU", format!("{:.2}%", container.cpu_pct)),
        widgets::kv(theme, "Memory", container.mem_usage.clone()),
        widgets::kv(theme, "Ports", container.ports.clone()),
        widgets::kv(theme, "Networks", container.networks.clone()),
        widgets::kv(theme, "Mounts", container.mounts.clone()),
        widgets::kv(theme, "Net I/O", container.net_io.clone()),
        widgets::kv(theme, "Block I/O", container.block_io.clone()),
        widgets::kv(theme, "PIDs", container.pids.clone()),
        Line::from(""),
        widgets::section(theme, "Command"),
        Line::from(Span::styled(
            container.command.clone(),
            Style::default().fg(theme.fg),
        )),
    ];
    draw_detail(frame, area, app, "Container", lines);
}

fn draw_service_detail(frame: &mut Frame, area: Rect, app: &App, service: &LaunchdService) {
    let theme = &app.theme;
    let lines = vec![
        widgets::kv(theme, "Label", service.label.clone()),
        widgets::kv(
            theme,
            "PID",
            service
                .pid
                .map(|p| p.to_string())
                .unwrap_or_else(|| "-".into()),
        ),
        widgets::kv(theme, "Exit status", service.status.to_string()),
        Line::from(""),
        Line::from(Span::styled(
            "A launchd szolgáltatás kezelése a launchctl/brew paranccsal történik.",
            Style::default().fg(theme.dim),
        )),
    ];
    draw_detail(frame, area, app, "Service", lines);
}

fn draw_detail(frame: &mut Frame, area: Rect, app: &App, title: &str, lines: Vec<Line>) {
    let theme = &app.theme;
    let rect = widgets::centered(area, 78, 68);
    frame.render_widget(Clear, rect);
    let block = widgets::panel(theme, title);
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    let [body, footer] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .style(Style::default().fg(theme.fg).bg(theme.panel_bg())),
        body,
    );
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            widgets::keycap(theme, "Esc"),
            Span::styled("  bezárás", Style::default().fg(theme.dim)),
        ])),
        footer,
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

fn section(theme: &Theme, text: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled("▍ ", Style::default().fg(theme.accent)),
        Span::styled(
            text.to_string(),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
    ])
}

fn key(theme: &Theme, keys: &str, description: &str) -> Line<'static> {
    Line::from(vec![
        Span::raw("  "),
        widgets::keycap(theme, keys),
        Span::styled(format!("  {description}"), Style::default().fg(theme.fg)),
    ])
}
