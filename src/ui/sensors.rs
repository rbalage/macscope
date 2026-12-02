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
            Layout::vertical([Constraint::Percentage(42), Constraint::Percentage(58)]).areas(area);
        draw_battery(frame, battery, app);
        draw_power(frame, power, app);
        return;
    }

    let [top, bottom] =
        Layout::vertical([Constraint::Percentage(46), Constraint::Percentage(54)]).areas(area);
    let [battery, power] =
        Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(top);
    draw_battery(frame, battery, app);
    draw_power(frame, power, app);

    let [temps, fans] =
        Layout::horizontal([Constraint::Percentage(62), Constraint::Percentage(38)]).areas(bottom);
    draw_temperatures(frame, temps, app);
    draw_fans(frame, fans, app);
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
                Line::from(Span::styled(
                    "Nincs akkumulátor",
                    Style::default().fg(theme.dim),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "Asztali Mac, vagy a pmset nem lát akkumulátort.",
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
                "Nincs rootless power minta",
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "A macmon sampler nem indult el. Apple Silicon szükséges;",
                Style::default().fg(theme.dim),
            )),
            Line::from(Span::styled(
                "Intel Macen a power/ANE adatok nem elérhetők.",
                Style::default().fg(theme.dim),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "CPU / GPU / ANE fogyasztás, frekvencia, fan és",
                Style::default().fg(theme.dim),
            )),
            Line::from(Span::styled(
                "hőmérséklet rootless macmon mintából jön.",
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

fn draw_temperatures(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let mut temps: Vec<(String, f32)> = app
        .sys
        .temperatures
        .iter()
        .map(|t| (t.label.clone(), t.celsius))
        .collect();
    if let Some(power) = &app.power {
        for (label, value) in &power.temperatures {
            if !temps.iter().any(|(existing, _)| existing == label) {
                temps.push((label.clone(), *value as f32));
            }
        }
    }
    temps.sort_by(|a, b| b.1.total_cmp(&a.1));

    let block = widgets::panel_badge(
        theme,
        "Thermal",
        if temps.is_empty() {
            "no sensors".to_string()
        } else {
            format!("{} sensors", temps.len())
        },
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 {
        return;
    }

    if temps.is_empty() {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(
                    "Nincs elérhető hőmérséklet szenzor.",
                    Style::default().fg(theme.dim),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "Apple Siliconon a PMU szenzorok általában root nélkül",
                    Style::default().fg(theme.dim),
                )),
                Line::from(Span::styled(
                    "is működnek; ha nem, próbáld az E billentyűt.",
                    Style::default().fg(theme.dim),
                )),
            ]),
            inner,
        );
        return;
    }

    let bar_width = (inner.width as usize).saturating_sub(34).max(4);
    let lines: Vec<Line> = temps
        .iter()
        .take(inner.height as usize)
        .map(|(label, celsius)| {
            let color = widgets::temperature_color(theme, *celsius);
            let ratio = ((*celsius as f64 - 20.0) / 80.0).clamp(0.0, 1.0);
            let mut spans = vec![Span::styled(
                format!("{} ", format::pad(label, 24)),
                Style::default().fg(theme.dim),
            )];
            spans.extend(widgets::solid_bar(theme, ratio, bar_width, color));
            spans.push(Span::raw(" "));
            spans.push(Span::styled(
                format!("{celsius:>5.1}°C"),
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            ));
            Line::from(spans)
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), inner);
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
    } else {
        lines.push(Line::from(Span::styled(
            "Ventilátor és thermal pressure a rootless",
            Style::default().fg(theme.dim),
        )));
        lines.push(Line::from(Span::styled(
            "macmon samplertől jön, ha elérhető.",
            Style::default().fg(theme.dim),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "A PMU hőmérsékletek root nélkül is elérhetők.",
        Style::default().fg(theme.dim),
    )));

    frame.render_widget(Paragraph::new(lines), inner);
}
