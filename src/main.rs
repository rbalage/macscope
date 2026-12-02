#[cfg(not(target_os = "macos"))]
compile_error!("macscope only supports macOS");

mod app;
mod cli;
mod collectors;
mod config;
mod event;
mod format;
mod theme;
mod ui;
mod workers;

use std::sync::mpsc;
use std::time::{Duration, Instant};

use anyhow::Result;
use clap::Parser;
use crossterm::event::{self as term_event, Event};

use crate::app::{App, Tab};
use crate::cli::Cli;
use crate::collectors::system::SystemCollector;
use crate::collectors::{battery, docker, gpu, ports, power, services};
use crate::config::Config;

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.init_config {
        let path = config::ensure_example()?;
        println!("config: {}", path.display());
        return Ok(());
    }

    let mut config = Config::load(cli.config.as_deref());
    if let Some(interval) = cli.interval {
        config.refresh_ms = interval;
    }
    if let Some(theme) = cli.theme.clone() {
        config.theme = theme;
    }
    if cli.dump {
        return dump(&config);
    }
    if cli.snapshot {
        return snapshot(config, cli.tab.as_deref());
    }

    let (tx, rx) = mpsc::channel();
    let mut app = App::new(config, tx)?;

    if let Some(name) = cli.tab.as_deref() {
        match Tab::from_name(name) {
            Some(tab) => app.set_tab(tab),
            None => eprintln!(
                "macscope: ismeretlen tab: {name} (dashboard, processes, gpu, sensors, docker, services, ports, logs, files)"
            ),
        }
    }

    let mut terminal = ratatui::init();
    let mut result: Result<()> = Ok(());
    let mut dirty = true;
    let mut last_draw = Instant::now();

    loop {
        if app.tick() {
            dirty = true;
        }
        if last_draw.elapsed() >= Duration::from_secs(1) {
            dirty = true;
        }

        if dirty {
            if let Err(err) = terminal.draw(|frame| ui::draw(frame, &mut app)) {
                result = Err(err.into());
                break;
            }
            dirty = false;
            last_draw = Instant::now();
        }

        match term_event::poll(Duration::from_millis(100)) {
            Ok(true) => match term_event::read() {
                Ok(Event::Key(key)) => {
                    app.handle_key(key);
                    dirty = true;
                }
                Ok(Event::Resize(_, _)) => dirty = true,
                Ok(_) => {}
                Err(err) => {
                    result = Err(err.into());
                    break;
                }
            },
            Ok(false) => {}
            Err(err) => {
                result = Err(err.into());
                break;
            }
        }

        let mut got_event = false;
        while let Ok(event) = rx.try_recv() {
            app.handle_event(event);
            got_event = true;
        }
        if got_event {
            dirty = true;
        }

        if !app.running {
            break;
        }
    }

    app.shutdown();
    ratatui::restore();
    result
}

fn snapshot(config: Config, tab: Option<&str>) -> Result<()> {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let (tx, rx) = mpsc::channel();
    let mut app = App::new(config, tx)?;
    if let Some(name) = tab
        && let Some(tab) = Tab::from_name(name)
    {
        app.set_tab(tab);
    }

    // Give the background collectors a moment so the snapshot is representative.
    let deadline = Instant::now() + Duration::from_millis(2600);
    while Instant::now() < deadline {
        while let Ok(event) = rx.try_recv() {
            app.handle_event(event);
        }
        app.tick();
        std::thread::sleep(Duration::from_millis(50));
    }

    let backend = TestBackend::new(140, 42);
    let mut terminal = Terminal::new(backend)?;
    terminal.draw(|frame| ui::draw(frame, &mut app))?;
    let buffer = terminal.backend().buffer();
    let width = buffer.area().width as usize;
    for row in buffer.content().chunks(width) {
        let line: String = row.iter().map(|cell| cell.symbol()).collect();
        println!("{}", line.trim_end());
    }

    app.shutdown();
    Ok(())
}

fn dump(config: &Config) -> Result<()> {
    let mut collector = SystemCollector::new(config.hide_root_processes)?;
    std::thread::sleep(Duration::from_millis(300));
    let system = collector.collect();
    let gpu = gpu::sample();
    let battery = battery::sample();
    let services = services::sample();
    let ports = ports::sample();
    let docker = docker::sample();
    let power = power::sample_once(1000).ok();

    let payload = serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "config": {
            "refresh_ms": config.refresh_ms,
            "theme": config.theme,
            "chart_bg": config.chart_bg,
        },
        "system": system,
        "gpu": gpu,
        "battery": battery,
        "services": {
            "brew": services.brew,
            "launchd_count": services.launchd.len(),
            "launchd_sample": services.launchd.iter().take(5).collect::<Vec<_>>(),
        },
        "ports": {
            "error": ports.error,
            "count": ports.rows.len(),
            "sample": ports.rows.iter().take(10).collect::<Vec<_>>(),
        },
        "docker": docker,
        "power": power,
    });
    println!("{}", serde_json::to_string_pretty(&payload)?);
    Ok(())
}
