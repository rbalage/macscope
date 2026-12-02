use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Row, Table};

use crate::app::App;
use crate::format;
use crate::ui::widgets;

pub fn draw(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = &app.theme;
    let root = app.files.root.display().to_string();
    let block = widgets::panel_badge(
        theme,
        format!("Files · {}", format::truncate_left(&root, 58)),
        if app.files.scanning {
            "scanning…".to_string()
        } else {
            "du".to_string()
        },
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 {
        return;
    }

    let [summary_area, table_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner);

    let total = app
        .files
        .data
        .total_bytes
        .max(app.files.data.entries.iter().map(|e| e.bytes).sum());
    let free = free_space(app);
    let mut summary = vec![
        Span::raw(" "),
        widgets::soft_pill(theme, format::bytes(total), theme.disk),
        Span::raw(" "),
        widgets::soft_pill(
            theme,
            format!("{} entries", app.files.data.entries.len()),
            theme.accent,
        ),
    ];
    if let Some(free) = free {
        summary.push(Span::raw(" "));
        summary.push(widgets::soft_pill(
            theme,
            format!("{} free", format::bytes(free)),
            theme.ok,
        ));
    }
    if app.files.scanning {
        summary.push(Span::raw(" "));
        summary.push(widgets::soft_pill(theme, "scanning…", theme.warn));
    }
    frame.render_widget(Paragraph::new(Line::from(summary)), summary_area);

    if app.files.data.entries.is_empty() {
        let text = if app.files.scanning {
            "Scanning directory sizes with du…".to_string()
        } else if let Some(error) = &app.files.data.error {
            format!("Error: {error}")
        } else {
            "Empty directory, or scanning has not started yet (r).".to_string()
        };
        frame.render_widget(
            Paragraph::new(Span::styled(text, Style::default().fg(theme.warn))),
            table_area,
        );
        return;
    }

    let len = app.files.data.entries.len();
    if app.files.table.selected().unwrap_or(0) >= len {
        app.files.table.select(Some(len - 1));
    } else if app.files.table.selected().is_none() {
        app.files.table.select(Some(0));
    }

    let header = Row::new(vec![
        Cell::from("SIZE"),
        Cell::from("NAME"),
        Cell::from("USAGE"),
    ])
    .style(
        Style::default()
            .fg(theme.accent)
            .bg(theme.key_bg())
            .add_modifier(Modifier::BOLD),
    );

    let max_bytes = app
        .files
        .data
        .entries
        .iter()
        .map(|e| e.bytes)
        .max()
        .unwrap_or(1)
        .max(1);
    let bar_width = 14usize;

    let rows: Vec<Row> = app
        .files
        .data
        .entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let ratio = entry.bytes as f64 / max_bytes as f64;
            let icon = if entry.is_dir { "▸" } else { "·" };
            let name = format!("{icon} {}", entry.name);
            let mut cells = vec![
                Cell::from(Span::styled(
                    format::bytes(entry.bytes),
                    Style::default().fg(theme.fg),
                )),
                Cell::from(Span::styled(
                    format::truncate(&name, 64),
                    Style::default().fg(if entry.is_dir { theme.accent } else { theme.fg }),
                )),
            ];
            cells.push(Cell::from(Line::from(widgets::gradient_bar(
                theme, ratio, bar_width, theme.disk, theme.warn,
            ))));
            let row = Row::new(cells);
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
            Constraint::Length(10),
            Constraint::Min(24),
            Constraint::Length(16),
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

    frame.render_stateful_widget(table, table_area, &mut app.files.table);
}

fn free_space(app: &App) -> Option<u64> {
    let root = app.files.root.as_os_str().to_string_lossy();
    app.sys
        .disks
        .iter()
        .filter(|disk| root.starts_with(&disk.mount))
        .max_by_key(|disk| disk.mount.len())
        .map(|disk| disk.available)
}
