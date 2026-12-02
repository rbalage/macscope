use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Row, Table};

use crate::app::App;
use crate::format;
use crate::ui::widgets;

pub fn draw(frame: &mut Frame, area: Rect, app: &mut App) {
    let brew_height = if app.services.brew_error.is_some() {
        4
    } else {
        (app.services.brew.len() as u16 + 3).clamp(4, 8)
    };
    let [brew_area, launchd_area] =
        Layout::vertical([Constraint::Length(brew_height), Constraint::Min(4)]).areas(area);

    draw_brew(frame, brew_area, app);
    draw_launchd(frame, launchd_area, app);
}

fn draw_brew(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let block = widgets::panel_badge(
        theme,
        "Homebrew services",
        format!("{} registered", app.services.brew.len()),
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 {
        return;
    }

    if let Some(error) = &app.services.brew_error {
        frame.render_widget(
            Paragraph::new(Span::styled(
                format!("brew services error: {error}"),
                Style::default().fg(theme.dim),
            )),
            inner,
        );
        return;
    }

    let header = Row::new(vec![
        Cell::from("NAME"),
        Cell::from("STATUS"),
        Cell::from("USER"),
    ])
    .style(
        Style::default()
            .fg(theme.accent)
            .bg(theme.key_bg())
            .add_modifier(Modifier::BOLD),
    );
    let rows: Vec<Row> = app
        .services
        .brew
        .iter()
        .enumerate()
        .map(|(index, service)| {
            let (color, dot) = match service.status.as_str() {
                "started" => (theme.ok, "●"),
                "error" => (theme.crit, "●"),
                "none" => (theme.dim, "○"),
                _ => (theme.warn, "●"),
            };
            let row = Row::new(vec![
                Cell::from(Span::styled(
                    format::truncate(&service.name, 24),
                    Style::default().fg(theme.fg),
                )),
                Cell::from(Line::from(vec![
                    Span::styled(format!("{dot} "), Style::default().fg(color)),
                    Span::styled(service.status.clone(), Style::default().fg(color)),
                ])),
                Cell::from(Span::styled(
                    service.user.clone(),
                    Style::default().fg(theme.dim),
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
            Constraint::Length(24),
            Constraint::Length(10),
            Constraint::Min(8),
        ],
    )
    .header(header)
    .column_spacing(1);
    frame.render_widget(table, inner);
}

fn draw_launchd(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = &app.theme;
    let len = app.filtered_services().len();

    if len == 0 {
        app.services_table.select(None);
    } else if app.services_table.selected().unwrap_or(0) >= len {
        app.services_table.select(Some(len - 1));
    } else if app.services_table.selected().is_none() {
        app.services_table.select(Some(0));
    }

    let filter = if app.service_filter.is_empty() {
        String::new()
    } else {
        format!(" · filter \"{}\"", app.service_filter)
    };
    let visibility = if app.hide_apple_services {
        " · Apple hidden"
    } else {
        ""
    };
    let block = widgets::panel_badge(
        theme,
        format!("launchd · {len} visible{filter}{visibility}"),
        format!("{} total", app.services.launchd.len()),
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if let Some(error) = &app.services.launchd_error {
        frame.render_widget(
            Paragraph::new(Span::styled(
                format!("launchctl error: {error}"),
                Style::default().fg(theme.crit),
            )),
            inner,
        );
        return;
    }

    let header = Row::new(vec![
        Cell::from("PID"),
        Cell::from("STATUS"),
        Cell::from("LABEL"),
    ])
    .style(
        Style::default()
            .fg(theme.accent)
            .bg(theme.key_bg())
            .add_modifier(Modifier::BOLD),
    );

    let rows: Vec<Row> = app
        .filtered_services()
        .iter()
        .enumerate()
        .map(|(index, service)| {
            let (color, text) = if service.status == 0 {
                (theme.ok, "ok".to_string())
            } else if service.status < 0 {
                (theme.crit, format!("signal {}", -service.status))
            } else {
                (theme.warn, format!("exit {}", service.status))
            };
            let row = Row::new(vec![
                Cell::from(Span::styled(
                    service
                        .pid
                        .map(|p| p.to_string())
                        .unwrap_or_else(|| "-".into()),
                    Style::default().fg(theme.dim),
                )),
                Cell::from(Line::from(vec![
                    Span::styled("● ", Style::default().fg(color)),
                    Span::styled(text, Style::default().fg(color)),
                ])),
                Cell::from(Span::styled(
                    service.label.clone(),
                    Style::default().fg(theme.fg),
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
            Constraint::Length(7),
            Constraint::Length(12),
            Constraint::Min(20),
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

    frame.render_stateful_widget(table, inner, &mut app.services_table);
}
