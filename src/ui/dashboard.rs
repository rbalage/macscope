use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Row, Table};

use crate::app::App;
use crate::format;
use crate::theme::Theme;
use crate::ui::graph::{BarGraph, DualBarGraph, MiniBars};
use crate::ui::widgets;

pub fn draw(frame: &mut Frame, area: Rect, app: &mut App) {
    if area.height < 16 {
        let [cpu, mem] =
            Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)])
                .areas(area);
        draw_cpu(frame, cpu, app);
        draw_mem(frame, mem, app);
        return;
    }

    if area.height < 34 {
        if area.height < 26 {
            let [top, mid] =
                Layout::vertical([Constraint::Percentage(56), Constraint::Percentage(44)])
                    .areas(area);
            let [cpu, mem] =
                Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)])
                    .areas(top);
            draw_cpu(frame, cpu, app);
            draw_mem(frame, mem, app);
            let [net, disk, gpu] = Layout::horizontal([
                Constraint::Percentage(38),
                Constraint::Percentage(34),
                Constraint::Percentage(28),
            ])
            .areas(mid);
            draw_net(frame, net, app);
            draw_disk(frame, disk, app);
            draw_gpu(frame, gpu, app);
            return;
        }

        let [top, mid, bottom] = Layout::vertical([
            Constraint::Percentage(48),
            Constraint::Percentage(30),
            Constraint::Min(4),
        ])
        .areas(area);
        let [cpu, mem] =
            Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).areas(top);
        draw_cpu(frame, cpu, app);
        draw_mem(frame, mem, app);
        let [net, disk, gpu] = Layout::horizontal([
            Constraint::Percentage(38),
            Constraint::Percentage(34),
            Constraint::Percentage(28),
        ])
        .areas(mid);
        draw_net(frame, net, app);
        draw_disk(frame, disk, app);
        draw_gpu(frame, gpu, app);
        draw_top_processes(frame, bottom, app);
        return;
    }

    let [hero, main, mid, bottom] = Layout::vertical([
        Constraint::Length(5),
        Constraint::Percentage(38),
        Constraint::Percentage(28),
        Constraint::Min(8),
    ])
    .areas(area);
    draw_kpis(frame, hero, app);

    let [cpu, mem] =
        Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).areas(main);
    draw_cpu(frame, cpu, app);
    draw_mem(frame, mem, app);

    let [net, disk, gpu] = Layout::horizontal([
        Constraint::Percentage(38),
        Constraint::Percentage(34),
        Constraint::Percentage(28),
    ])
    .areas(mid);
    draw_net(frame, net, app);
    draw_disk(frame, disk, app);
    draw_gpu(frame, gpu, app);

    draw_top_processes(frame, bottom, app);
}

fn draw_kpis(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let cards = Layout::horizontal([
        Constraint::Ratio(1, 4),
        Constraint::Ratio(1, 4),
        Constraint::Ratio(1, 4),
        Constraint::Ratio(1, 4),
    ])
    .spacing(1)
    .split(area);

    let (rx, tx) = app.sys.aggregate_net();
    let active_iface = app
        .sys
        .nets
        .iter()
        .max_by(|a, b| (a.rx_bps + a.tx_bps).total_cmp(&(b.rx_bps + b.tx_bps)))
        .map(|net| net.name.as_str())
        .unwrap_or("-");

    let power_w = app
        .power
        .as_ref()
        .and_then(|p| p.combined_power_mw.or(p.package_power_mw))
        .map(|mw| mw / 1000.0);
    let power_sub = app.power.as_ref().map(|p| {
        format!(
            "CPU {:.1}W · GPU {:.1}W",
            p.cpu_power_mw.unwrap_or(0.0) / 1000.0,
            p.gpu_power_mw.unwrap_or(0.0) / 1000.0
        )
    });

    let freq = cpu_frequency(app);
    draw_kpi_card(
        frame,
        cards[0],
        theme,
        "CPU",
        &format!("{:.1}%", app.sys.cpu.global),
        &format!("{} · {freq}", app.sys.describe_cores()),
        app.cpu_hist.as_slice(),
        100,
        theme.cpu,
        theme.net_rx,
        false,
    );
    draw_kpi_card(
        frame,
        cards[1],
        theme,
        "MEM",
        &format!("{:.1}%", app.sys.mem_used_ratio() * 100.0),
        &format!(
            "{} / {}",
            format::bytes(app.sys.mem.used),
            format::bytes(app.sys.mem.total)
        ),
        app.mem_hist.as_slice(),
        100,
        theme.mem,
        theme.ane,
        false,
    );
    draw_kpi_card(
        frame,
        cards[2],
        theme,
        "POWER",
        &power_w
            .map(|w| format!("{w:.1} W"))
            .unwrap_or_else(|| "N/A".into()),
        power_sub.as_deref().unwrap_or("rootless macmon sampler"),
        app.power_hist.as_slice(),
        widgets::nice_max(app.power_hist.max()),
        theme.disk,
        theme.warn,
        app.power.is_none(),
    );
    draw_kpi_card(
        frame,
        cards[3],
        theme,
        "NET",
        &format!("↓ {}", format::rate(rx)),
        &format!("↑ {} · {active_iface}", format::rate(tx)),
        app.rx_hist.as_slice(),
        widgets::rate_scale(app.rx_hist.max().max(app.tx_hist.max())),
        theme.net_rx,
        theme.net_tx,
        false,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_kpi_card(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    title: &str,
    value: &str,
    subtitle: &str,
    history: &[u64],
    max: u64,
    low: ratatui::style::Color,
    high: ratatui::style::Color,
    muted: bool,
) {
    let block = ratatui::widgets::Block::default()
        .borders(ratatui::widgets::Borders::ALL)
        .border_type(ratatui::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.border))
        .style(Style::default().bg(theme.panel_bg()));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 || inner.width < 8 {
        return;
    }

    let value_width = value.chars().count();
    let used = title.chars().count() + 2 + value_width;
    let spaces = (inner.width as usize).saturating_sub(used + 1);
    let header = Line::from(vec![
        Span::styled(
            "● ",
            Style::default().fg(if muted { theme.dim } else { high }),
        ),
        Span::styled(
            format!("{title} "),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" ".repeat(spaces), Style::default()),
        Span::styled(
            value.to_string(),
            Style::default()
                .fg(if muted { theme.dim } else { high })
                .add_modifier(Modifier::BOLD),
        ),
    ]);

    let [head_area, sub_area, graph_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
    ])
    .areas(inner);

    frame.render_widget(Paragraph::new(header), head_area);
    frame.render_widget(
        Paragraph::new(Span::styled(
            format::truncate(subtitle, inner.width as usize),
            Style::default().fg(theme.dim),
        )),
        sub_area,
    );
    if muted {
        frame.render_widget(
            MiniBars::new(history, max, theme.dim, theme.dim),
            graph_area,
        );
    } else {
        frame.render_widget(MiniBars::new(history, max, low, high), graph_area);
    }
}

fn draw_cpu(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let sys = &app.sys;
    let freq = cpu_frequency(app);
    let block = widgets::panel_badge(theme, "CPU", format!("{} · {}", sys.describe_cores(), freq));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 || inner.width < 20 {
        return;
    }

    let columns = if inner.width >= 64 { 2 } else { 1 };
    let core_rows = sys.cores.len().div_ceil(columns) as u16;
    let cores_h = core_rows.min(inner.height.saturating_sub(1));
    let chart_h = inner.height.saturating_sub(1 + cores_h);
    let [summary_area, cores_area, chart_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(cores_h),
        Constraint::Length(chart_h),
    ])
    .areas(inner);

    let summary = Line::from(vec![
        Span::styled(
            format!("{:>5.1}%", sys.cpu.global),
            Style::default()
                .fg(widgets::usage_color(theme, sys.cpu.global as f64))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("  CPU usage", Style::default().fg(theme.dim)),
    ]);
    frame.render_widget(Paragraph::new(summary), summary_area);

    if cores_area.height > 0 {
        let [left, _gap, right] = Layout::horizontal([
            Constraint::Percentage(if columns == 2 { 49 } else { 100 }),
            Constraint::Length(if columns == 2 { 2 } else { 0 }),
            Constraint::Percentage(if columns == 2 { 49 } else { 0 }),
        ])
        .areas(cores_area);

        let bar_width = |width: u16| (width as usize).saturating_sub(19).max(3);
        let column = |items: &[f32], start: usize, width: u16| -> Vec<Line<'static>> {
            items
                .iter()
                .enumerate()
                .map(|(offset, usage)| {
                    let index = start + offset;
                    widgets::gradient_meter(
                        theme,
                        &format!("C{index:<2}"),
                        &format!("{usage:.0}%"),
                        *usage as f64 / 100.0,
                        bar_width(width),
                        theme.cpu,
                        theme.net_rx,
                    )
                })
                .collect()
        };

        let half = sys.cores.len().div_ceil(columns.max(1));
        let left_lines = column(&sys.cores[..half.min(sys.cores.len())], 0, left.width);
        frame.render_widget(Paragraph::new(left_lines), left);
        if columns == 2 && half < sys.cores.len() {
            let right_lines = column(&sys.cores[half..], half, right.width);
            frame.render_widget(Paragraph::new(right_lines), right);
        }
    }

    if chart_h >= 3 {
        let chart_bg = app.chart_bg_color(theme);
        let plot = widgets::chart_surface(frame, chart_area, theme, chart_bg, "100%", "50%", "0%");
        frame.render_widget(
            BarGraph::new(
                app.cpu_hist.as_slice(),
                100,
                theme.cpu,
                theme.net_rx,
                app.chart_fade_bg(theme),
            ),
            plot,
        );
    }
}

fn draw_mem(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let mem = &app.sys.mem;
    let block = widgets::panel_badge(
        theme,
        "MEM",
        format!("{} / {}", format::bytes(mem.used), format::bytes(mem.total)),
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 || inner.width < 20 {
        return;
    }

    let (pressure, pressure_level) = app.sys.mem_pressure_label();
    let pressure_color = match pressure_level {
        4 => theme.crit,
        2 => theme.warn,
        _ => theme.ok,
    };
    let used_ratio = app.sys.mem_used_ratio();
    let summary = Line::from(vec![
        Span::styled(
            format!("{:>5.1}%", used_ratio * 100.0),
            Style::default()
                .fg(widgets::usage_color(theme, used_ratio * 100.0))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("  pressure ", Style::default().fg(theme.dim)),
        widgets::soft_pill(theme, pressure, pressure_color),
    ]);

    let [summary_area, rest] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner);
    frame.render_widget(Paragraph::new(summary), summary_area);
    if rest.height == 0 {
        return;
    }

    let bar_width = (rest.width as usize).saturating_sub(19).max(4);
    let available = app.sys.mem_available_effective();
    let app_mem = app.sys.mem_app();
    let cached = app.sys.mem_cached();
    let other = app.sys.mem_other();
    let legend = |items: &[(&str, u64, ratatui::style::Color)]| -> Line<'static> {
        let mut spans = vec![Span::raw(" ")];
        for (label, bytes, color) in items {
            if *bytes == 0 {
                continue;
            }
            spans.push(Span::styled("■ ", Style::default().fg(*color)));
            spans.push(Span::styled(
                (*label).to_string(),
                Style::default().fg(theme.dim),
            ));
            spans.push(Span::styled(
                format!(" {}", format::bytes(*bytes)),
                Style::default().fg(theme.fg),
            ));
            spans.push(Span::raw("  "));
        }
        Line::from(spans)
    };

    let mut lines = vec![
        Line::from(widgets::stacked_bar(
            &[
                (mem.wired, theme.dim),
                (app_mem, theme.mem),
                (mem.compressed, theme.warn),
                (cached, theme.accent),
                (other, theme.gpu),
                (mem.free, theme.border),
            ],
            rest.width as usize,
        )),
        legend(&[
            ("Wired", mem.wired, theme.dim),
            ("App", app_mem, theme.mem),
            ("Compr.", mem.compressed, theme.warn),
        ]),
        legend(&[
            ("Cached", cached, theme.accent),
            ("Free", mem.free, theme.border),
            ("Other", other, theme.gpu),
        ]),
        Line::from(""),
        widgets::gradient_meter(
            theme,
            "Used",
            &format!("{:.0}%", used_ratio * 100.0),
            used_ratio,
            bar_width,
            theme.mem,
            theme.ane,
        ),
        widgets::gradient_meter(
            theme,
            "Swap",
            &format!("{:.0}%", ratio(mem.swap_used, mem.swap_total) * 100.0),
            ratio(mem.swap_used, mem.swap_total),
            bar_width,
            theme.gpu,
            theme.mem,
        ),
        {
            let mut line = widgets::kv(theme, "Available", format::bytes(available));
            line.spans.push(Span::styled(
                "  reclaimable",
                Style::default().fg(theme.dim),
            ));
            line
        },
        Line::from(vec![
            Span::styled("  ", Style::default()),
            Span::styled(
                format!(
                    "{} total · {} swap used / {}",
                    format::bytes(mem.total),
                    format::bytes(mem.swap_used),
                    format::bytes(mem.swap_total)
                ),
                Style::default().fg(theme.dim),
            ),
        ]),
    ];

    let mut top: Vec<&crate::collectors::system::ProcRow> = app.sys.processes.iter().collect();
    top.sort_by_key(|process| std::cmp::Reverse(process.rss));
    // Reserve at least 3 rows for the memory history chart.
    if rest.height as usize >= lines.len() + 5 {
        let spare = rest.height as usize - lines.len() - 3;
        let slots = spare.saturating_sub(2).min(3);
        if slots > 0 {
            lines.push(Line::from(""));
            lines.push(widgets::section(theme, "Top memory"));
            let max_rss = top.first().map(|process| process.rss).unwrap_or(1).max(1);
            for process in top.iter().take(slots) {
                let bar_width = (rest.width as usize).saturating_sub(34).max(4);
                let mut spans = vec![Span::styled(
                    format!("{} ", format::pad(&format::truncate(&process.name, 14), 15)),
                    Style::default().fg(theme.fg),
                )];
                spans.extend(widgets::gradient_bar(
                    theme,
                    process.rss as f64 / max_rss as f64,
                    bar_width,
                    theme.mem,
                    theme.ane,
                ));
                spans.push(Span::raw(" "));
                spans.push(Span::styled(
                    format::bytes(process.rss),
                    Style::default().fg(theme.dim),
                ));
                lines.push(Line::from(spans));
            }
        }
    }

    let used_rows = (lines.len() as u16).min(rest.height);
    let chart_h = rest.height.saturating_sub(used_rows);
    if chart_h >= 3 {
        let [text_area, chart_area] =
            Layout::vertical([Constraint::Length(used_rows), Constraint::Min(0)]).areas(rest);
        frame.render_widget(Paragraph::new(lines), text_area);
        let plot = widgets::chart_surface(
            frame,
            chart_area,
            theme,
            app.chart_bg_color(theme),
            "100%",
            "50%",
            "0%",
        );
        frame.render_widget(
            BarGraph::new(
                app.mem_hist.as_slice(),
                100,
                theme.mem,
                theme.ane,
                app.chart_fade_bg(theme),
            ),
            plot,
        );
    } else {
        frame.render_widget(Paragraph::new(lines), rest);
    }
}

fn draw_net(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let (rx, tx) = app.sys.aggregate_net();
    let block = widgets::panel_badge_line(
        theme,
        "NET",
        Line::from(vec![
            Span::styled(
                format!(" ↓ {} ", format::rate(rx)),
                Style::default().fg(theme.net_rx),
            ),
            Span::styled(
                format!(" ↑ {} ", format::rate(tx)),
                Style::default().fg(theme.net_tx),
            ),
        ]),
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height < 3 || inner.width < 20 {
        return;
    }

    let mut nets: Vec<&crate::collectors::system::NetInfo> = app
        .sys
        .nets
        .iter()
        .filter(|net| {
            let primary = matches!(net.name.as_str(), "en0" | "en1" | "en4" | "en5" | "en6");
            net.rx_bps + net.tx_bps > 0.0 || (primary && net.rx_total + net.tx_total > 0)
        })
        .collect();
    nets.sort_by(|a, b| (b.rx_bps + b.tx_bps).total_cmp(&(a.rx_bps + a.tx_bps)));

    let total_rx: u64 = app.sys.nets.iter().map(|net| net.rx_total).sum();
    let total_tx: u64 = app.sys.nets.iter().map(|net| net.tx_total).sum();
    let iface_limit = inner.height.saturating_sub(4).clamp(1, 5) as usize;
    let iface_rows = nets.len().min(iface_limit) + 1;
    let chart_h = inner.height.saturating_sub(iface_rows as u16).max(3);
    let [chart_area, ifaces_area] =
        Layout::vertical([Constraint::Length(chart_h), Constraint::Min(0)]).areas(inner);

    let hist_max = app.rx_hist.max().max(app.tx_hist.max());
    let max = widgets::rate_scale(hist_max);
    let plot = widgets::chart_surface(
        frame,
        chart_area,
        theme,
        app.chart_bg_color(theme),
        format::rate(max as f64),
        "0".to_string(),
        format::rate(max as f64),
    );
    frame.render_widget(
        DualBarGraph::new(
            app.rx_hist.as_slice(),
            app.tx_hist.as_slice(),
            max,
            theme.net_rx,
            theme.net_tx,
            app.chart_fade_bg(theme),
        ),
        plot,
    );

    if ifaces_area.height > 0 {
        let show_ip = ifaces_area.width >= 46;
        let mut lines: Vec<Line> = nets
            .iter()
            .take(iface_limit)
            .map(|net| {
                let mut spans = vec![Span::styled(
                    format!("{:<5}", format::truncate(&net.name, 5)),
                    Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                )];
                if show_ip {
                    spans.push(Span::styled(
                        format!(" {:<15}", format::truncate(&net.ip, 15)),
                        Style::default().fg(theme.dim),
                    ));
                }
                spans.push(Span::styled(
                    format!(" ↓{:>9} ", format::rate(net.rx_bps)),
                    Style::default().fg(theme.net_rx),
                ));
                spans.push(Span::styled(
                    format!("↑{:>9}", format::rate(net.tx_bps)),
                    Style::default().fg(theme.net_tx),
                ));
                Line::from(spans)
            })
            .collect();
        if lines.is_empty() {
            lines.push(Line::from(Span::styled(
                "no active interface",
                Style::default().fg(theme.dim),
            )));
        }
        lines.push(Line::from(vec![
            Span::styled("Σ ", Style::default().fg(theme.dim)),
            Span::styled(
                format!("↓ {} ", format::bytes(total_rx)),
                Style::default().fg(theme.net_rx),
            ),
            Span::styled(
                format!("↑ {}", format::bytes(total_tx)),
                Style::default().fg(theme.net_tx),
            ),
        ]));
        frame.render_widget(Paragraph::new(lines), ifaces_area);
    }
}

fn draw_disk(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let (read, write) = app.sys.aggregate_disk();
    let block = widgets::panel_badge_line(
        theme,
        "DISK",
        Line::from(vec![
            Span::styled(
                format!(" R {} ", format::rate(read)),
                Style::default().fg(theme.disk),
            ),
            Span::styled(
                format!(" W {} ", format::rate(write)),
                Style::default().fg(theme.cpu),
            ),
        ]),
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 || inner.width < 20 {
        return;
    }

    let bar_width = (inner.width as usize).saturating_sub(19).max(4);
    let mut lines = Vec::new();
    for disk in app.sys.disks.iter().take(3) {
        let used = disk.total.saturating_sub(disk.available);
        let label = if disk.mount == "/" {
            "root".to_string()
        } else {
            format::truncate(disk.mount.trim_start_matches("/Volumes/"), 8)
        };
        lines.push(widgets::gradient_meter(
            theme,
            &label,
            &format!("{:.0}%", ratio(used, disk.total) * 100.0),
            ratio(used, disk.total),
            bar_width,
            theme.disk,
            theme.warn,
        ));
        lines.push(Line::from(Span::styled(
            format::truncate(
                &format!(
                    "         {} free / {} · {}",
                    format::bytes(disk.available),
                    format::bytes(disk.total),
                    disk.fs
                ),
                inner.width as usize,
            ),
            Style::default().fg(theme.dim),
        )));
        if lines.len() + 2 > inner.height as usize {
            break;
        }
    }
    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "no mounted volumes",
            Style::default().fg(theme.dim),
        )));
    }

    let total_read: u64 = app.sys.disks.iter().map(|disk| disk.read_total).sum();
    let total_write: u64 = app.sys.disks.iter().map(|disk| disk.write_total).sum();
    if inner.height as usize > lines.len() + 2 {
        lines.push(Line::from(vec![
            Span::styled("Σ I/O  ", Style::default().fg(theme.dim)),
            Span::styled(
                format!("R {} ", format::bytes(total_read)),
                Style::default().fg(theme.disk),
            ),
            Span::styled(
                format!("W {}", format::bytes(total_write)),
                Style::default().fg(theme.cpu),
            ),
        ]));
    }

    let used_rows = lines.len() as u16;
    let chart_h = inner.height.saturating_sub(used_rows);
    if chart_h >= 3 {
        let [text_area, chart_area] =
            Layout::vertical([Constraint::Length(used_rows), Constraint::Min(0)]).areas(inner);
        frame.render_widget(Paragraph::new(lines), text_area);
        let hist_max = app.disk_read_hist.max().max(app.disk_write_hist.max());
        let max = widgets::rate_scale(hist_max);
        let plot = widgets::chart_surface(
            frame,
            chart_area,
            theme,
            app.chart_bg_color(theme),
            format::rate(max as f64),
            "0".to_string(),
            format::rate(max as f64),
        );
        frame.render_widget(
            DualBarGraph::new(
                app.disk_read_hist.as_slice(),
                app.disk_write_hist.as_slice(),
                max,
                theme.disk,
                theme.cpu,
                app.chart_fade_bg(theme),
            ),
            plot,
        );
    } else {
        frame.render_widget(Paragraph::new(lines), inner);
    }
}

fn draw_gpu(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let gpu = &app.gpu;
    let block = widgets::panel_badge(
        theme,
        "GPU",
        if gpu.available {
            format!("{} cores", gpu.cores)
        } else {
            String::new()
        },
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 || inner.width < 18 {
        return;
    }

    if !gpu.available {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(
                    "GPU data unavailable",
                    Style::default().fg(theme.warn),
                )),
                Line::from(Span::styled(
                    gpu.error.clone().unwrap_or_else(|| "unknown error".into()),
                    Style::default().fg(theme.dim),
                )),
            ]),
            inner,
        );
        return;
    }

    let bar_width = (inner.width as usize).saturating_sub(19).max(3);
    let mut lines = vec![
        widgets::gradient_meter(
            theme,
            "Device",
            &format!("{:.0}%", gpu.device_util),
            gpu.device_util as f64 / 100.0,
            bar_width,
            theme.gpu,
            theme.ane,
        ),
        widgets::gradient_meter(
            theme,
            "Renderer",
            &format!("{:.0}%", gpu.renderer_util),
            gpu.renderer_util as f64 / 100.0,
            bar_width,
            theme.gpu,
            theme.ane,
        ),
        widgets::gradient_meter(
            theme,
            "Tiler",
            &format!("{:.0}%", gpu.tiler_util),
            gpu.tiler_util as f64 / 100.0,
            bar_width,
            theme.gpu,
            theme.ane,
        ),
    ];
    if inner.height as usize > lines.len() + 2 {
        let memory_ratio = if gpu.mem_allocated > 0 {
            gpu.mem_in_use as f64 / gpu.mem_allocated as f64
        } else {
            0.0
        };
        lines.push(widgets::gradient_meter(
            theme,
            "VRAM",
            &format::bytes(gpu.mem_in_use),
            memory_ratio,
            bar_width,
            theme.mem,
            theme.gpu,
        ));
    }
    if inner.height as usize > lines.len() + 2 {
        lines.push(widgets::kv(
            theme,
            "Metal",
            if gpu.metal.is_empty() {
                "-".to_string()
            } else {
                gpu.metal.clone()
            },
        ));
    }
    if let Some(power) = app.gpu_power_line()
        && inner.height as usize > lines.len() + 2
    {
        lines.push(widgets::kv(theme, "Power", power));
    }

    let used_rows = lines.len() as u16;
    let chart_h = inner.height.saturating_sub(used_rows);
    if chart_h >= 3 {
        let [text_area, chart_area] =
            Layout::vertical([Constraint::Length(used_rows), Constraint::Min(0)]).areas(inner);
        frame.render_widget(Paragraph::new(lines), text_area);
        let plot = widgets::chart_surface(
            frame,
            chart_area,
            theme,
            app.chart_bg_color(theme),
            "100%",
            "50%",
            "0%",
        );
        frame.render_widget(
            BarGraph::new(
                app.gpu_hist.as_slice(),
                100,
                theme.gpu,
                theme.ane,
                app.chart_fade_bg(theme),
            ),
            plot,
        );
    } else {
        frame.render_widget(Paragraph::new(lines), inner);
    }
}

fn draw_top_processes(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let block = widgets::panel_badge(
        theme,
        "Top processes",
        format!("{} active", app.sys.processes.len()),
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 {
        return;
    }
    let header = Row::new(vec![
        Cell::from("PID"),
        Cell::from("NAME"),
        Cell::from("CPU"),
        Cell::from("MEM%"),
        Cell::from("RSS"),
    ])
    .style(
        Style::default()
            .fg(theme.accent)
            .add_modifier(Modifier::BOLD),
    );

    let rows: Vec<Row> = app
        .sys
        .top_by_cpu(inner.height as usize)
        .into_iter()
        .enumerate()
        .map(|(index, process)| {
            let mut cells = vec![
                Cell::from(Span::styled(
                    process.pid.to_string(),
                    Style::default().fg(theme.dim),
                )),
                Cell::from(Span::styled(
                    format::truncate(&process.name, 26),
                    Style::default().fg(theme.fg),
                )),
            ];
            let mut cpu_spans = vec![];
            cpu_spans.extend(widgets::gradient_bar(
                theme,
                process.cpu as f64 / 100.0,
                5,
                theme.cpu,
                theme.net_rx,
            ));
            cpu_spans.push(Span::raw(" "));
            cpu_spans.push(Span::styled(
                format!("{:>5.1}", process.cpu),
                Style::default().fg(widgets::value_color(theme, process.cpu as f64)),
            ));
            cells.push(Cell::from(Line::from(cpu_spans)));
            cells.push(Cell::from(Span::styled(
                format!("{:>5.1}", process.mem_pct),
                Style::default().fg(theme.mem),
            )));
            cells.push(Cell::from(Span::styled(
                format::bytes(process.rss),
                Style::default().fg(theme.dim),
            )));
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
            Constraint::Length(7),
            Constraint::Min(22),
            Constraint::Length(12),
            Constraint::Length(6),
            Constraint::Length(10),
        ],
    )
    .header(header)
    .column_spacing(1);
    frame.render_widget(table, inner);
}

fn cpu_frequency(app: &App) -> String {
    app.power
        .as_ref()
        .and_then(|p| p.p_freq_mhz.or(p.e_freq_mhz))
        .filter(|mhz| *mhz > 0.0)
        .map(|mhz| format!("{:.2} GHz", mhz / 1000.0))
        .or_else(|| {
            (app.sys.cpu.frequency_mhz > 0)
                .then(|| format!("{:.2} GHz", app.sys.cpu.frequency_mhz as f64 / 1000.0))
        })
        .unwrap_or_else(|| "-".into())
}

fn ratio(value: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        value as f64 / total as f64
    }
}
