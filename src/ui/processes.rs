use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Row, Table};

use crate::app::{App, ProcessSort};
use crate::format;
use crate::ui::widgets;

pub fn draw(frame: &mut Frame, area: Rect, app: &mut App) {
    let indices = app.sorted_process_indices();
    let len = indices.len();
    if len == 0 {
        app.procs.table.select(None);
    } else if app.procs.table.selected().unwrap_or(0) >= len {
        app.procs.table.select(Some(len - 1));
    } else if app.procs.table.selected().is_none() {
        app.procs.table.select(Some(0));
    }

    let cpu_bar = area.width >= 110;
    let show_rss = area.width >= 100;
    let show_status = area.width >= 122;
    let show_user = area.width >= 132;

    let running = app
        .sys
        .processes
        .iter()
        .filter(|p| p.status == "Run")
        .count();
    let arrow = if app.procs.desc { "▼" } else { "▲" };
    let active = match app.procs.sort {
        ProcessSort::Cpu => format!("CPU {arrow}"),
        ProcessSort::Mem => format!("MEM {arrow}"),
        ProcessSort::Pid => format!("PID {arrow}"),
        ProcessSort::Name => format!("NAME {arrow}"),
        ProcessSort::User => format!("USER {arrow}"),
        ProcessSort::Start => format!("START {arrow}"),
    };
    let filter = if app.procs.filter.is_empty() {
        String::new()
    } else {
        format!(" · filter \"{}\"", app.procs.filter)
    };
    let title = format!("Processes · {len} visible · {running} running · sort {active}{filter}");

    let block = widgets::panel_badge(
        &app.theme,
        title,
        format!("{} total", app.sys.processes.len()),
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let theme = &app.theme;
    let view_height = inner.height.saturating_sub(1) as usize;
    let selected = app
        .procs
        .table
        .selected()
        .unwrap_or(0)
        .min(len.saturating_sub(1));
    let start = if view_height == 0 || len <= view_height {
        0
    } else {
        selected
            .saturating_sub(view_height / 2)
            .min(len - view_height)
    };
    let end = (start + view_height).min(len);
    let mut render_state = ratatui::widgets::TableState::default();
    if len > 0 && view_height > 0 {
        render_state.select(Some(selected.saturating_sub(start)));
    }

    let sort_header = |label: &str, sort: ProcessSort| {
        let text = if app.procs.sort == sort {
            format!("{label}{arrow}")
        } else {
            label.to_string()
        };
        Cell::from(Span::styled(text, Style::default().fg(theme.accent)))
    };

    let mut header_cells = vec![sort_header("PID", ProcessSort::Pid)];
    header_cells.push(if cpu_bar {
        sort_header("CPU", ProcessSort::Cpu)
    } else {
        sort_header("CPU%", ProcessSort::Cpu)
    });
    header_cells.push(sort_header("MEM%", ProcessSort::Mem));
    if show_rss {
        header_cells.push(Cell::from(Span::styled(
            "RSS",
            Style::default().fg(theme.accent),
        )));
    }
    if show_status {
        header_cells.push(Cell::from(Span::styled(
            "STATE",
            Style::default().fg(theme.accent),
        )));
    }
    if show_user {
        header_cells.push(sort_header("USER", ProcessSort::User));
    }
    header_cells.push(sort_header("NAME", ProcessSort::Name));
    header_cells.push(Cell::from(Span::styled(
        "COMMAND",
        Style::default().fg(theme.accent),
    )));

    let mut widths = vec![Constraint::Length(7)];
    widths.push(Constraint::Length(if cpu_bar { 13 } else { 6 }));
    widths.push(Constraint::Length(6));
    if show_rss {
        widths.push(Constraint::Length(9));
    }
    if show_status {
        widths.push(Constraint::Length(7));
    }
    if show_user {
        widths.push(Constraint::Length(10));
    }
    widths.push(Constraint::Length(22));
    widths.push(Constraint::Min(10));

    let header = Row::new(header_cells)
        .style(
            Style::default()
                .fg(theme.accent)
                .bg(theme.key_bg())
                .add_modifier(Modifier::BOLD),
        )
        .bottom_margin(0);

    let rows: Vec<Row> = indices[start..end]
        .iter()
        .enumerate()
        .filter_map(|(row_index, index)| {
            app.sys.processes.get(*index).map(|process| {
                let mut cells = vec![Cell::from(Span::styled(
                    process.pid.to_string(),
                    Style::default().fg(theme.dim),
                ))];
                if cpu_bar {
                    let mut spans = widgets::gradient_bar(
                        theme,
                        process.cpu as f64 / 100.0,
                        6,
                        theme.cpu,
                        theme.net_rx,
                    );
                    spans.push(Span::raw(" "));
                    spans.push(Span::styled(
                        format!("{:>5.1}", process.cpu),
                        Style::default().fg(widgets::value_color(theme, process.cpu as f64)),
                    ));
                    cells.push(Cell::from(Line::from(spans)));
                } else {
                    cells.push(Cell::from(Span::styled(
                        format!("{:>5.1}", process.cpu),
                        Style::default().fg(widgets::value_color(theme, process.cpu as f64)),
                    )));
                }
                cells.push(Cell::from(Span::styled(
                    format!("{:>5.1}", process.mem_pct),
                    Style::default().fg(theme.mem),
                )));
                if show_rss {
                    cells.push(Cell::from(Span::styled(
                        format::bytes(process.rss),
                        Style::default().fg(theme.fg),
                    )));
                }
                if show_status {
                    let color = match process.status.as_str() {
                        "Run" => theme.ok,
                        "Sleep" => theme.dim,
                        "Stop" => theme.warn,
                        "Zombie" => theme.crit,
                        _ => theme.fg,
                    };
                    cells.push(Cell::from(Span::styled(
                        process.status.clone(),
                        Style::default().fg(color),
                    )));
                }
                if show_user {
                    cells.push(Cell::from(Span::styled(
                        format::truncate(&process.user, 10),
                        Style::default().fg(theme.dim),
                    )));
                }
                cells.push(Cell::from(Span::styled(
                    format::truncate(&process.name, 22),
                    Style::default().fg(theme.fg),
                )));
                cells.push(Cell::from(Span::styled(
                    format::truncate(&process.cmd, inner.width as usize),
                    Style::default().fg(theme.dim),
                )));

                let row = Row::new(cells);
                if row_index % 2 == 1 {
                    row.style(Style::default().bg(theme.row_alt()))
                } else {
                    row
                }
            })
        })
        .collect();

    let table = Table::new(rows, widths)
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

    frame.render_stateful_widget(table, inner, &mut render_state);
}
