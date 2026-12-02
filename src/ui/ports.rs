use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Row, Table};

use crate::app::App;
use crate::format;
use crate::ui::widgets;

pub fn draw(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = &app.theme;
    let len = app.filtered_ports().len();

    if len == 0 {
        app.ports_table.select(None);
    } else if app.ports_table.selected().unwrap_or(0) >= len {
        app.ports_table.select(Some(len - 1));
    } else if app.ports_table.selected().is_none() {
        app.ports_table.select(Some(0));
    }

    let tcp = app.ports.rows.iter().filter(|r| r.proto == "TCP").count();
    let udp = app.ports.rows.len().saturating_sub(tcp);
    let filter = if app.port_filter_text.is_empty() {
        String::new()
    } else {
        format!(" · filter \"{}\"", app.port_filter_text)
    };
    let block = widgets::panel_badge(
        theme,
        format!(
            "Listening ports · {} · {len} visible{filter}",
            app.port_filter.label()
        ),
        format!("TCP {tcp} · UDP {udp}"),
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if let Some(error) = &app.ports.error
        && app.ports.rows.is_empty()
    {
        frame.render_widget(
            Paragraph::new(Span::styled(
                format!("lsof hiba: {error}"),
                Style::default().fg(theme.crit),
            )),
            inner,
        );
        return;
    }

    if app.ports.rows.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(
                "Nincs listening port (vagy a lsof nem adott eredményt).",
                Style::default().fg(theme.dim),
            )),
            inner,
        );
        return;
    }

    let header = Row::new(vec![
        Cell::from("PROTO"),
        Cell::from("PORT"),
        Cell::from("BIND"),
        Cell::from("PROCESS"),
        Cell::from("PID"),
        Cell::from("USER"),
        Cell::from("STATE"),
    ])
    .style(
        Style::default()
            .fg(theme.accent)
            .bg(theme.key_bg())
            .add_modifier(Modifier::BOLD),
    );

    let rows: Vec<Row> = app
        .filtered_ports()
        .iter()
        .enumerate()
        .map(|(index, row)| {
            let proto_color = if row.proto == "TCP" {
                theme.accent
            } else {
                theme.mem
            };
            let process_name = app
                .sys
                .processes
                .iter()
                .find(|process| process.pid == row.pid)
                .map(|process| process.name.as_str())
                .filter(|name| !name.is_empty())
                .unwrap_or(&row.command);
            let line = Row::new(vec![
                Cell::from(Span::styled(
                    format!(" {} ", row.proto),
                    Style::default().fg(proto_color).bg(theme.tint(proto_color)),
                )),
                Cell::from(Span::styled(
                    row.port.to_string(),
                    Style::default()
                        .fg(theme.accent)
                        .add_modifier(Modifier::BOLD),
                )),
                Cell::from(Span::styled(
                    format::truncate(&row.address, 18),
                    Style::default().fg(theme.net_rx),
                )),
                Cell::from(Span::styled(
                    format::truncate(process_name, 26),
                    Style::default().fg(theme.fg),
                )),
                Cell::from(Span::styled(
                    row.pid.to_string(),
                    Style::default().fg(theme.dim),
                )),
                Cell::from(Span::styled(
                    format::truncate(&row.user, 10),
                    Style::default().fg(theme.dim),
                )),
                Cell::from(Span::styled(
                    row.state.clone(),
                    Style::default().fg(theme.ok),
                )),
            ]);
            if index % 2 == 1 {
                line.style(Style::default().bg(theme.row_alt()))
            } else {
                line
            }
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(7),
            Constraint::Length(6),
            Constraint::Length(18),
            Constraint::Min(18),
            Constraint::Length(7),
            Constraint::Length(10),
            Constraint::Length(9),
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

    frame.render_stateful_widget(table, inner, &mut app.ports_table);
}
