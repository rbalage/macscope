use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicI32;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use crate::collectors::{battery, docker, files, gpu, ports, services};
use crate::event::AppEvent;

/// Background samplers. Slow or platform-specific collectors run off the UI
/// thread and report back over the channel.
pub fn spawn_all(tx: Sender<AppEvent>) {
    spawn("gpu", Duration::from_secs(3), {
        let tx = tx.clone();
        move || {
            let data = gpu::sample();
            let _ = tx.send(AppEvent::Gpu(Box::new(data)));
        }
    });

    spawn("battery", Duration::from_secs(15), {
        let tx = tx.clone();
        move || {
            let data = battery::sample();
            let _ = tx.send(AppEvent::Battery(Box::new(data)));
        }
    });

    spawn("docker", Duration::from_secs(8), {
        let tx = tx.clone();
        move || {
            let data = docker::sample();
            let _ = tx.send(AppEvent::Docker(Box::new(data)));
        }
    });

    spawn("services", Duration::from_secs(30), {
        let tx = tx.clone();
        move || {
            let data = services::sample();
            let _ = tx.send(AppEvent::Services(Box::new(data)));
        }
    });

    spawn("ports", Duration::from_secs(10), {
        let tx = tx.clone();
        move || {
            let data = ports::sample();
            let _ = tx.send(AppEvent::Ports(Box::new(data)));
        }
    });
}

fn spawn<F>(name: &str, interval: Duration, mut sample: F)
where
    F: FnMut() + Send + 'static,
{
    let _ = thread::Builder::new()
        .name(name.to_string())
        .spawn(move || {
            loop {
                sample();
                thread::sleep(interval);
            }
        });
}

/// One-shot directory size scan, triggered from the Files tab.
pub fn spawn_file_scan(
    tx: Sender<AppEvent>,
    root: PathBuf,
    generation: u64,
    pid_slot: Arc<AtomicI32>,
) {
    let _ = thread::Builder::new().name("files".into()).spawn(move || {
        let data = files::scan(&root, generation, &pid_slot);
        let _ = tx.send(AppEvent::Files(Box::new(data)));
    });
}
