use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Row, Table, Wrap};

use crate::app::App;
use crate::format;
use crate::ui::widgets;

pub fn draw(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = &app.theme;

    if !app.docker.available {
        let block = widgets::panel_badge(theme, "Docker", "daemon offline");
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let error = app
            .docker
            .error
            .clone()
            .unwrap_or_else(|| "docker daemon nem elérhető".into());
        let lines = vec![
            Line::from(Span::styled(
                "A Docker daemon nem elérhető.",
                Style::default().fg(theme.warn).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(error, Style::default().fg(theme.dim))),
            Line::from(""),
            Line::from(Span::styled(
                "Indítsd el valamelyiket:",
                Style::default().fg(theme.fg),
            )),
            Line::from(vec![
                widgets::keycap(theme, "colima start"),
                Span::styled("   Colima", Style::default().fg(theme.dim)),
            ]),
            Line::from(vec![
                widgets::keycap(theme, "open -a Docker"),
                Span::styled("   Docker Desktop", Style::default().fg(theme.dim)),
            ]),
            Line::from(""),
            Line::from(Span::styled(
                "A panel 8 mp-enként automatikusan újrapróbálja.",
                Style::default().fg(theme.dim),
            )),
        ];
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
        return;
    }

    let len = app.docker.containers.len();
    if len == 0 {
        app.docker_table.select(None);
    } else if app.docker_table.selected().unwrap_or(0) >= len {
        app.docker_table.select(Some(len - 1));
    } else if app.docker_table.selected().is_none() {
        app.docker_table.select(Some(0));
    }

    let title = format!("Docker · {} running", app.docker.running);
    let block = widgets::panel_badge(theme, title, format!("{} total", app.docker.total));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if app.docker.containers.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "Nincsenek konténerek.",
                Style::default().fg(theme.dim),
            ))),
            inner,
        );
        return;
    }

    let header = Row::new(vec![
        Cell::from("NAME"),
        Cell::from("STATE"),
        Cell::from("CPU"),
        Cell::from("MEM"),
        Cell::from("STATUS"),
        Cell::from("IMAGE"),
        Cell::from("PORTS"),
    ])
    .style(
        Style::default()
            .fg(theme.accent)
            .bg(theme.key_bg())
            .add_modifier(Modifier::BOLD),
    );

    let rows: Vec<Row> = app
        .docker
        .containers
        .iter()
        .enumerate()
        .map(|(index, container)| {
            let (state_color, state_bg) = match container.state.as_str() {
                "running" => (theme.bg, theme.ok),
                "paused" => (theme.bg, theme.warn),
                "exited" | "dead" => (theme.bg, theme.crit),
                _ => (theme.fg, theme.key_bg()),
            };
            let mut cpu_spans =
                widgets::gradient_bar(theme, container.cpu_pct / 100.0, 5, theme.cpu, theme.net_rx);
            cpu_spans.push(Span::raw(" "));
            cpu_spans.push(Span::styled(
                format!("{:>5.1}%", container.cpu_pct),
                Style::default().fg(widgets::value_color(theme, container.cpu_pct)),
            ));
            let row = Row::new(vec![
                Cell::from(Span::styled(
                    format::truncate(&container.name, 18),
                    Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                )),
                Cell::from(Span::styled(
                    format!(" {} ", format::truncate(&container.state, 8)),
                    Style::default()
                        .fg(state_color)
                        .bg(state_bg)
                        .add_modifier(Modifier::BOLD),
                )),
                Cell::from(Line::from(cpu_spans)),
                Cell::from(Span::styled(
                    format::truncate(&container.mem_usage, 18),
                    Style::default().fg(theme.mem),
                )),
                Cell::from(Span::styled(
                    format::truncate(&container.status, 20),
                    Style::default().fg(theme.dim),
                )),
                Cell::from(Span::styled(
                    format::truncate(&container.image, 22),
                    Style::default().fg(theme.dim),
                )),
                Cell::from(Span::styled(
                    format::truncate(&container.ports, 24),
                    Style::default().fg(theme.net_rx),
                )),
            ]);
            if index % 2 == 1 {
                row.style(Style::default().bg(theme.row_alt()))
            } else {
                row
            }
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(18),
            Constraint::Length(11),
            Constraint::Length(13),
            Constraint::Length(18),
            Constraint::Min(14),
            Constraint::Length(20),
            Constraint::Min(14),
        ],
    )
    .header(header)
    .column_spacing(1)
    .row_highlight_style(
        Style::default()
            .bg(theme.selected_bg)
            .fg(theme.fg)
            .add_modifier(Modifier::BOLD),
    )
    .highlight_symbol(Line::from(Span::styled(
        "▌ ",
        Style::default().fg(theme.accent),
    )));

    frame.render_stateful_widget(table, inner, &mut app.docker_table);
}
