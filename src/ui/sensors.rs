use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::format;
use crate::theme::Theme;
use crate::ui::widgets;

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    if area.height < 18 {
        let [battery, power] =
            Layout::vertical([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(area);
        draw_battery(frame, battery, app);
        draw_power(frame, power, app);
        return;
    }

    // Content-sized top cards, then a full-width thermal grid. The old 2x2
    // split left large empty areas under the battery and the fans panel.
    let top_h = if area.height >= 32 {
        12
    } else if area.height >= 24 {
        10
    } else {
        8
    }
    .min(area.height.saturating_sub(6));
    let [top, bottom] =
        Layout::vertical([Constraint::Length(top_h), Constraint::Min(0)]).areas(area);
    let [battery, power, fans] = Layout::horizontal([
        Constraint::Percentage(30),
        Constraint::Percentage(42),
        Constraint::Percentage(28),
    ])
    .areas(top);
    draw_battery(frame, battery, app);
    draw_power(frame, power, app);
    draw_fans(frame, fans, app);
    draw_temperatures(frame, bottom, app);
}

fn draw_battery(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let battery = &app.battery;
    let badge = if battery.present {
        if battery.charging {
            "charging"
        } else if battery.source.contains("AC") {
            "AC power"
        } else {
            "on battery"
        }
    } else {
        "n/a"
    };
    let block = widgets::panel_badge(theme, "Battery", badge);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 {
        return;
    }

    if !battery.present {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled("No battery", Style::default().fg(theme.dim))),
                Line::from(""),
                Line::from(Span::styled(
                    "Desktop Mac, or pmset sees no battery.",
                    Style::default().fg(theme.dim),
                )),
            ]),
            inner,
        );
        return;
    }

    let color = if battery.percent <= 20 {
        theme.crit
    } else if battery.percent <= 40 {
        theme.warn
    } else {
        theme.ok
    };

    let [head, bar_area, details] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(inner);

    let head_line = Line::from(vec![
        Span::styled(
            format!("{:>3}%", battery.percent),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        widgets::soft_pill(theme, battery.state.clone(), color),
        if let Some(time) = &battery.time_remaining {
            Span::styled(
                format!("  {time} remaining"),
                Style::default().fg(theme.dim),
            )
        } else {
            Span::raw("")
        },
    ]);
    frame.render_widget(Paragraph::new(head_line), head);

    let mut bar_spans = vec![Span::raw(" ")];
    bar_spans.extend(widgets::gradient_bar(
        theme,
        battery.percent as f64 / 100.0,
        (inner.width as usize).saturating_sub(2),
        color,
        Theme::lighten(color, 0.35),
    ));
    frame.render_widget(Paragraph::new(Line::from(bar_spans)), bar_area);

    let details_lines = vec![
        widgets::kv(theme, "Source", battery.source.clone()),
        widgets::kv(theme, "State", battery.state.clone()),
        widgets::kv(
            theme,
            "Time",
            battery.time_remaining.clone().unwrap_or_else(|| "—".into()),
        ),
    ];
    frame.render_widget(Paragraph::new(details_lines), details);
}

fn draw_power(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let Some(power) = &app.power else {
        let block = widgets::panel_badge(theme, "Power", "rootless");
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let color = if app.power_error {
            theme.crit
        } else {
            theme.warn
        };
        let lines = vec![
            Line::from(Span::styled(
                "No rootless power sample",
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "The macmon sampler did not start. Apple Silicon is required;",
                Style::default().fg(theme.dim),
            )),
            Line::from(Span::styled(
                "power/ANE data is unavailable on Intel Macs.",
                Style::default().fg(theme.dim),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "CPU / GPU / ANE power, frequency, fans and",
                Style::default().fg(theme.dim),
            )),
            Line::from(Span::styled(
                "temperature come from a rootless macmon sample.",
                Style::default().fg(theme.dim),
            )),
            Line::from(""),
            Line::from(Span::styled(
                format!("status: {}", app.power_status),
                Style::default().fg(theme.dim),
            )),
        ];
        frame.render_widget(Paragraph::new(lines), inner);
        return;
    };

    let combined = power
        .combined_power_mw
        .or(power.package_power_mw)
        .unwrap_or(0.0);
    let block = widgets::panel_badge(theme, "Power", format!("{:.2} W total", combined / 1000.0));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 || inner.width < 18 {
        return;
    }

    let scale = combined.max(1000.0);
    let bar_width = (inner.width as usize).saturating_sub(19).max(4);

    let mut lines = vec![
        Line::from(vec![
            Span::styled(
                format!("{:.2} W", combined / 1000.0),
                Style::default().fg(theme.disk).add_modifier(Modifier::BOLD),
            ),
            Span::raw("  "),
            widgets::soft_pill(
                theme,
                power
                    .thermal_pressure
                    .clone()
                    .unwrap_or_else(|| "thermal n/a".into()),
                if power
                    .thermal_pressure
                    .as_deref()
                    .is_some_and(|p| !p.eq_ignore_ascii_case("nominal"))
                {
                    theme.warn
                } else {
                    theme.ok
                },
            ),
        ]),
        Line::from(""),
        widgets::gradient_meter(
            theme,
            "CPU",
            &format!("{:.0} mW", power.cpu_power_mw.unwrap_or(0.0)),
            power.cpu_power_mw.unwrap_or(0.0) / scale,
            bar_width,
            theme.cpu,
            theme.net_rx,
        ),
        widgets::gradient_meter(
            theme,
            "GPU",
            &format!("{:.0} mW", power.gpu_power_mw.unwrap_or(0.0)),
            power.gpu_power_mw.unwrap_or(0.0) / scale,
            bar_width,
            theme.gpu,
            theme.ane,
        ),
        widgets::gradient_meter(
            theme,
            "ANE",
            &format!("{:.0} mW", power.ane_power_mw.unwrap_or(0.0)),
            power.ane_power_mw.unwrap_or(0.0) / scale,
            bar_width,
            theme.ane,
            theme.disk,
        ),
        Line::from(""),
        Line::from(vec![
            Span::styled("P ", Style::default().fg(theme.dim)),
            Span::styled(
                format!("{:.0} MHz", power.p_freq_mhz.unwrap_or(0.0)),
                Style::default().fg(theme.cpu),
            ),
            Span::styled("  E ", Style::default().fg(theme.dim)),
            Span::styled(
                format!("{:.0} MHz", power.e_freq_mhz.unwrap_or(0.0)),
                Style::default().fg(theme.net_tx),
            ),
            Span::styled("  GPU ", Style::default().fg(theme.dim)),
            Span::styled(
                format!("{:.0} MHz", power.gpu_freq_mhz.unwrap_or(0.0)),
                Style::default().fg(theme.gpu),
            ),
        ]),
    ];
    if inner.height as usize > lines.len() + 1 {
        lines.push(Line::from(vec![
            Span::styled("GPU active ", Style::default().fg(theme.dim)),
            Span::styled(
                format!("{:.1}%", power.gpu_active_pct.unwrap_or(0.0)),
                Style::default().fg(theme.gpu),
            ),
            Span::styled("   ANE active ", Style::default().fg(theme.dim)),
            Span::styled(
                format!("{:.1}%", power.ane_active_pct.unwrap_or(0.0)),
                Style::default().fg(theme.ane),
            ),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

struct Sensor {
    label: String,
    rank: u8,
    order: u32,
    celsius: f32,
}

/// Turn raw PMU keys into names a human can understand while keeping the
/// original key available in the dim suffix.
fn sensor_info(raw: &str) -> (String, u8, u32) {
    if raw == "CPU avg" {
        return ("CPU average".into(), 0, 0);
    }
    if raw == "GPU avg" {
        return ("GPU average".into(), 1, 0);
    }
    if let Some(rest) = raw.strip_prefix("PMU tdie") {
        let order = rest.parse::<u32>().unwrap_or(0);
        return (format!("SoC die {order}"), 4, order);
    }
    if let Some(rest) = raw.strip_prefix("PMU tdev") {
        let order = rest.parse::<u32>().unwrap_or(0);
        return (format!("SoC device {order}"), 5, order);
    }
    if let Some(rest) = raw.strip_prefix("PMU TP") {
        if let Some(number) = rest.strip_suffix('s') {
            let order = number.parse::<u32>().unwrap_or(0);
            return (format!("CPU cluster {order}"), 2, order);
        }
        if let Some(number) = rest.strip_suffix('g') {
            let order = number.parse::<u32>().unwrap_or(0);
            return (format!("GPU cluster {order}"), 3, order);
        }
    }
    if raw == "PMU tcal" {
        return ("Calibration".into(), 6, 0);
    }
    if let Some(rest) = raw.strip_prefix("PMU ") {
        return (format!("PMU {rest}"), 7, 0);
    }
    (raw.to_string(), 7, 0)
}

fn draw_temperatures(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let mut raw_temps: Vec<(String, f32)> = app
        .sys
        .temperatures
        .iter()
        .map(|t| (t.label.clone(), t.celsius))
        .collect();
    if let Some(power) = &app.power {
        for (label, value) in &power.temperatures {
            if !raw_temps.iter().any(|(existing, _)| existing == label) {
                raw_temps.push((label.clone(), *value as f32));
            }
        }
    }

    let mut sensors: Vec<Sensor> = raw_temps
        .into_iter()
        .map(|(raw, celsius)| {
            let (label, rank, order) = sensor_info(&raw);
            Sensor {
                label,
                rank,
                order,
                celsius,
            }
        })
        .collect();
    sensors.sort_by(|a, b| (a.rank, a.order, &a.label).cmp(&(b.rank, b.order, &b.label)));

    let badge = if sensors.is_empty() {
        "no sensors".to_string()
    } else {
        let avg = sensors.iter().map(|s| s.celsius).sum::<f32>() / sensors.len() as f32;
        format!("{} sensors · avg {avg:.1}°C", sensors.len())
    };
    let block = widgets::panel_badge(theme, "Thermal", badge);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 {
        return;
    }

    if sensors.is_empty() {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(
                    "No temperature sensor available.",
                    Style::default().fg(theme.dim),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "On Apple Silicon, PMU sensors usually work without root;",
                    Style::default().fg(theme.dim),
                )),
                Line::from(Span::styled(
                    "if not, the power sampler may not have started.",
                    Style::default().fg(theme.dim),
                )),
            ]),
            inner,
        );
        return;
    }

    let (hottest, hottest_temp) = sensors
        .iter()
        .max_by(|a, b| a.celsius.total_cmp(&b.celsius))
        .map(|s| (s.label.clone(), s.celsius))
        .unwrap_or_default();
    let [summary_area, body] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("Hottest ", Style::default().fg(theme.dim)),
            Span::styled(hottest, Style::default().fg(theme.fg)),
            Span::styled(
                format!("  {hottest_temp:.1}°C"),
                Style::default().fg(widgets::temperature_color(theme, hottest_temp)),
            ),
            Span::styled(
                "  ·  grouped by CPU / GPU / SoC",
                Style::default().fg(theme.dim),
            ),
        ])),
        summary_area,
    );
    if body.height == 0 || body.width < 20 {
        return;
    }

    let rows = body.height as usize;
    let count = sensors.len();
    let two_line = count <= rows && rows >= 6;
    let columns = if two_line || count <= rows * 2 { 2 } else { 3 };
    let per_col = count.div_ceil(columns);
    let constraints: Vec<Constraint> = (0..columns).map(|_| Constraint::Fill(1)).collect();
    let areas = Layout::horizontal(constraints).split(body);

    let draw_column = |frame: &mut Frame, area: Rect, items: &[Sensor], two_line: bool| {
        if area.height == 0 || area.width < 12 {
            return;
        }
        let width = area.width as usize;
        let name_w = width.saturating_sub(if two_line { 7 } else { 13 }).max(6);
        let mut lines: Vec<Line> = Vec::new();
        let max_items = if two_line {
            (area.height as usize) / 2
        } else {
            area.height as usize
        };
        for sensor in items.iter().take(max_items) {
            let color = widgets::temperature_color(theme, sensor.celsius);
            let ratio = ((sensor.celsius as f64 - 20.0) / 80.0).clamp(0.0, 1.0);
            let label = format::truncate(&sensor.label, name_w);
            if two_line {
                lines.push(Line::from(vec![
                    Span::styled(format!("{label:<name_w$}"), Style::default().fg(theme.fg)),
                    Span::styled(
                        format!("{:>5.1}°C", sensor.celsius),
                        Style::default().fg(color).add_modifier(Modifier::BOLD),
                    ),
                ]));
                let mut bar = vec![Span::raw(" ")];
                bar.extend(widgets::solid_bar(
                    theme,
                    ratio,
                    width.saturating_sub(2).max(4),
                    color,
                ));
                lines.push(Line::from(bar));
            } else {
                let bar_w = width.saturating_sub(name_w + 8).max(4);
                let mut spans = vec![Span::styled(
                    format!("{label:<name_w$}"),
                    Style::default().fg(theme.fg),
                )];
                spans.extend(widgets::solid_bar(theme, ratio, bar_w, color));
                spans.push(Span::styled(
                    format!("{:>5.1}°C", sensor.celsius),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ));
                lines.push(Line::from(spans));
            }
        }
        frame.render_widget(Paragraph::new(lines), area);
    };

    for (index, area) in areas.iter().enumerate() {
        let start = index * per_col;
        if start >= count {
            break;
        }
        let end = (start + per_col).min(count);
        draw_column(frame, *area, &sensors[start..end], two_line);
    }
}

fn draw_fans(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let badge = app
        .power
        .as_ref()
        .and_then(|p| p.thermal_pressure.clone())
        .unwrap_or_else(|| "rootless".into());
    let block = widgets::panel_badge(theme, "Fans & thermal", badge);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 {
        return;
    }

    let mut lines: Vec<Line> = Vec::new();
    if let Some(power) = &app.power {
        if power.fans_rpm.is_empty() {
            lines.push(widgets::kv(theme, "Fan", "n/a"));
        } else {
            let bar_width = (inner.width as usize).saturating_sub(19).max(3);
            for (index, rpm) in power.fans_rpm.iter().enumerate() {
                lines.push(widgets::gradient_meter(
                    theme,
                    &format!("Fan {index}"),
                    &format!("{rpm} rpm"),
                    *rpm as f64 / 6000.0,
                    bar_width,
                    theme.net_rx,
                    theme.net_tx,
                ));
            }
        }
        if let Some(pressure) = &power.thermal_pressure {
            let color = if pressure.eq_ignore_ascii_case("nominal") {
                theme.ok
            } else {
                theme.warn
            };
            lines.push(Line::from(""));
            lines.push(Line::from(vec![
                Span::styled("Pressure  ", Style::default().fg(theme.dim)),
                widgets::status_pill(theme, pressure.clone(), color),
            ]));
        }
        if let Some(active) = power.cpu_active_pct {
            lines.push(Line::from(""));
            lines.push(widgets::kv(theme, "CPU active", format!("{active:.1}%")));
        }
        if let Some(temp) = app
            .sys
            .temperatures
            .iter()
            .map(|t| t.celsius)
            .max_by(f32::total_cmp)
        {
            lines.push(widgets::kv(theme, "Hottest", format!("{temp:.1}°C")));
        }
    } else {
        lines.push(Line::from(Span::styled(
            "Fans and thermal pressure come from the",
            Style::default().fg(theme.dim),
        )));
        lines.push(Line::from(Span::styled(
            "rootless macmon sampler when available.",
            Style::default().fg(theme.dim),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "PMU temperatures are available without root.",
        Style::default().fg(theme.dim),
    )));

    frame.render_widget(Paragraph::new(lines), inner);
}
