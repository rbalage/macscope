use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::format;
use crate::ui::graph::BarGraph;
use crate::ui::widgets;

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let gpu = &app.gpu;

    if !gpu.available {
        let block = widgets::panel_badge(theme, "GPU", "ioreg");
        let inner = block.inner(area);
        frame.render_widget(block, area);
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(
                    "GPU data unavailable",
                    Style::default().fg(theme.warn).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    gpu.error.clone().unwrap_or_else(|| "unknown error".into()),
                    Style::default().fg(theme.dim),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "The ioreg IOAccelerator query works on Intel and Apple Silicon",
                    Style::default().fg(theme.dim),
                )),
                Line::from(Span::styled(
                    "machines without root.",
                    Style::default().fg(theme.dim),
                )),
            ]),
            inner,
        );
        return;
    }

    let top_h = if area.height >= 34 { 12 } else { 10 }.min(area.height / 2);
    let [top, bottom] =
        Layout::vertical([Constraint::Length(top_h), Constraint::Min(0)]).areas(area);
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(48), Constraint::Percentage(52)]).areas(top);
    draw_stats(frame, left, app);
    draw_power(frame, right, app);

    if bottom.height >= 8 {
        let [util, power] =
            Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
                .areas(bottom);
        draw_util_history(frame, util, app);
        draw_power_history(frame, power, app);
    }
}

fn gpu_axis_max(history_max: u64) -> u64 {
    if history_max <= 10 {
        10
    } else if history_max <= 25 {
        25
    } else if history_max <= 50 {
        50
    } else {
        100
    }
}

fn draw_stats(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let gpu = &app.gpu;
    let block = widgets::panel_badge(theme, "GPU", format!("{} · {} cores", gpu.name, gpu.cores));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 || inner.width < 20 {
        return;
    }
    let state = if gpu.device_util < 1.0 {
        ("idle", theme.dim)
    } else {
        ("active", theme.gpu)
    };
    let bar_width = (inner.width as usize).saturating_sub(19).max(4);
    let mut lines = vec![
        Line::from(vec![
            Span::styled(
                format!("{:>5.1}%", gpu.device_util),
                Style::default()
                    .fg(widgets::value_color(theme, gpu.device_util as f64))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("  device utilization  ", Style::default().fg(theme.dim)),
            widgets::soft_pill(theme, state.0, state.1),
        ]),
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

    let ratio = if gpu.mem_allocated > 0 {
        gpu.mem_in_use as f64 / gpu.mem_allocated as f64
    } else {
        0.0
    };
    lines.push(widgets::gradient_meter(
        theme,
        "VRAM",
        &format!("{:.0}%", ratio * 100.0),
        ratio,
        bar_width,
        theme.gpu,
        theme.ane,
    ));
    lines.push(widgets::kv(
        theme,
        "In use",
        format!(
            "{} / {}",
            format::bytes(gpu.mem_in_use),
            format::bytes(gpu.mem_allocated)
        ),
    ));
    lines.push(widgets::kv(theme, "Metal", gpu.metal.clone()));
    if let Some(temp) = app.power.as_ref().and_then(|power| {
        power
            .temperatures
            .iter()
            .find(|(label, _)| label.eq_ignore_ascii_case("GPU avg"))
            .map(|(_, value)| *value)
    }) {
        lines.push(widgets::kv(theme, "GPU temp", format!("{temp:.1}°C")));
    }
    frame.render_widget(
        Paragraph::new(lines).wrap(ratatui::widgets::Wrap { trim: true }),
        inner,
    );
}

fn draw_util_history(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let max = gpu_axis_max(app.gpu_hist.max());
    let block = widgets::panel_badge(theme, "GPU utilization history", format!("0–{max}%"));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height < 3 || inner.width < 24 {
        return;
    }
    let plot = widgets::chart_surface(
        frame,
        inner,
        theme,
        app.chart_bg_color(theme),
        format!("{max}%"),
        format!("{}%", max / 2),
        "0%",
    );
    frame.render_widget(
        BarGraph::new(
            app.gpu_hist.as_slice(),
            max,
            theme.gpu,
            theme.ane,
            app.chart_fade_bg(theme),
        ),
        plot,
    );
}

fn draw_power_history(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let max = widgets::nice_max(app.power_hist.max()).max(1000);
    let block = widgets::panel_badge(theme, "Power history", "rootless · W");
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height < 3 || inner.width < 24 {
        return;
    }
    let plot = widgets::chart_surface(
        frame,
        inner,
        theme,
        app.chart_bg_color(theme),
        format!("{:.1} W", max as f64 / 1000.0),
        format!("{:.1} W", max as f64 / 2000.0),
        "0",
    );
    frame.render_widget(
        BarGraph::new(
            app.power_hist.as_slice(),
            max,
            theme.disk,
            theme.warn,
            app.chart_fade_bg(theme),
        ),
        plot,
    );
}

fn draw_power(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let gpu = &app.gpu;
    let title = if app.power.is_some() {
        "Power & ANE"
    } else {
        "Power & ANE · rootless"
    };
    let block = widgets::panel_badge(
        theme,
        title,
        app.power
            .as_ref()
            .and_then(|p| p.thermal_pressure.clone())
            .unwrap_or_else(|| "N/A".into()),
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 || inner.width < 18 {
        return;
    }
    let mut lines = Vec::new();
    if let Some(power) = &app.power {
        let scale = power
            .combined_power_mw
            .or(power.package_power_mw)
            .unwrap_or(5000.0)
            .max(1000.0);
        let bar_width = (inner.width as usize).saturating_sub(19).max(4);
        lines.push(widgets::gradient_meter(
            theme,
            "CPU",
            &format!("{:.0} mW", power.cpu_power_mw.unwrap_or(0.0)),
            power.cpu_power_mw.unwrap_or(0.0) / scale,
            bar_width,
            theme.cpu,
            theme.net_rx,
        ));
        lines.push(widgets::gradient_meter(
            theme,
            "GPU",
            &format!("{:.0} mW", power.gpu_power_mw.unwrap_or(0.0)),
            power.gpu_power_mw.unwrap_or(0.0) / scale,
            bar_width,
            theme.gpu,
            theme.ane,
        ));
        lines.push(widgets::gradient_meter(
            theme,
            "ANE",
            &format!("{:.0} mW", power.ane_power_mw.unwrap_or(0.0)),
            power.ane_power_mw.unwrap_or(0.0) / scale,
            bar_width,
            theme.ane,
            theme.disk,
        ));
        lines.push(Line::from(""));
        lines.push(widgets::kv(
            theme,
            "Combined",
            power
                .combined_power_mw
                .or(power.package_power_mw)
                .map(|v| format!("{:.2} W", v / 1000.0))
                .unwrap_or_else(|| "-".into()),
        ));
        lines.push(widgets::kv(
            theme,
            "GPU freq",
            format!("{:.0} MHz", power.gpu_freq_mhz.unwrap_or(0.0)),
        ));
        lines.push(widgets::kv(
            theme,
            "GPU active",
            format!("{:.1}%", power.gpu_active_pct.unwrap_or(0.0)),
        ));
        lines.push(widgets::kv(
            theme,
            "ANE active",
            format!("{:.1}%", power.ane_active_pct.unwrap_or(0.0)),
        ));
        lines.push(widgets::kv(
            theme,
            "ANE freq",
            format!("{:.0} MHz", power.ane_freq_mhz.unwrap_or(0.0)),
        ));
        if inner.height as usize > lines.len() + 1 {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                "Power and ANE data come from the rootless macmon sampler.",
                Style::default().fg(theme.dim),
            )));
        }
    } else {
        lines.push(Line::from(Span::styled(
            "Rootless power sampler unavailable.",
            Style::default().fg(theme.warn).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "GPU utilization and VRAM come from ioreg.",
            Style::default().fg(theme.dim),
        )));
        lines.push(Line::from(Span::styled(
            "CPU/GPU/ANE power, fans and temperature",
            Style::default().fg(theme.dim),
        )));
        lines.push(Line::from(Span::styled(
            "come from the rootless macmon sampler (no sudo).",
            Style::default().fg(theme.dim),
        )));
        lines.push(Line::from(""));
        let ratio = if gpu.mem_allocated > 0 {
            gpu.mem_in_use as f64 / gpu.mem_allocated as f64
        } else {
            0.0
        };
        let bar_width = (inner.width as usize).saturating_sub(19).max(4);
        lines.push(widgets::gradient_meter(
            theme,
            "VRAM",
            &format!("{:.0}%", ratio * 100.0),
            ratio,
            bar_width,
            theme.gpu,
            theme.ane,
        ));
        lines.push(widgets::kv(theme, "In use", format::bytes(gpu.mem_in_use)));
        lines.push(widgets::kv(
            theme,
            "Allocated",
            format::bytes(gpu.mem_allocated),
        ));
        lines.push(Line::from(""));
        lines.push(widgets::kv(theme, "Status", app.power_status.clone()));
    }

    frame.render_widget(
        Paragraph::new(lines).wrap(ratatui::widgets::Wrap { trim: true }),
        inner,
    );
}
