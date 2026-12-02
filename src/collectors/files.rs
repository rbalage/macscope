use serde::Serialize;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

#[derive(Debug, Clone, Default, Serialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub bytes: u64,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct FilesData {
    pub root: String,
    pub entries: Vec<FileEntry>,
    pub total_bytes: u64,
    pub error: Option<String>,
    pub generation: u64,
}

pub fn scan(root: &Path, generation: u64, pid_slot: &Arc<AtomicI32>) -> FilesData {
    if !root.exists() {
        return FilesData {
            root: root.display().to_string(),
            error: Some("az útvonal nem létezik".into()),
            generation,
            ..Default::default()
        };
    }

    let child = match Command::new("du")
        .args(["-x", "-d", "1", "-k"])
        .arg(root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
    {
        Ok(child) => child,
        Err(err) => {
            return FilesData {
                root: root.display().to_string(),
                error: Some(format!("du hiba: {err}")),
                generation,
                ..Default::default()
            };
        }
    };
    pid_slot.store(child.id() as i32, Ordering::Relaxed);
    let output = child.wait_with_output();
    pid_slot.store(0, Ordering::Relaxed);
    let output = match output {
        Ok(output) => output,
        Err(err) => {
            return FilesData {
                root: root.display().to_string(),
                error: Some(format!("du hiba: {err}")),
                generation,
                ..Default::default()
            };
        }
    };

    let text = String::from_utf8_lossy(&output.stdout);
    let mut entries = Vec::new();
    let mut total_bytes = 0;
    let root_str = root.to_string_lossy();

    for line in text.lines() {
        let Some((size_text, path_text)) = line.split_once('\t') else {
            continue;
        };
        let Ok(kib) = size_text.trim().parse::<u64>() else {
            continue;
        };
        let bytes = kib.saturating_mul(1024);
        if path_text == root_str {
            total_bytes = bytes;
            continue;
        }
        let path = PathBuf::from(path_text);
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path_text.to_string());
        let is_dir = path.is_dir();
        entries.push(FileEntry {
            name,
            path: path_text.to_string(),
            bytes,
            is_dir,
        });
    }

    entries.sort_by_key(|entry| std::cmp::Reverse(entry.bytes));
    entries.truncate(500);

    let error = if entries.is_empty() && !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Some(if stderr.trim().is_empty() {
            "a beolvasás nem adott eredményt (jogosultság?)".into()
        } else {
            stderr.lines().next().unwrap_or("du hiba").to_string()
        })
    } else {
        None
    };

    FilesData {
        root: root.display().to_string(),
        entries,
        total_bytes,
        error,
        generation,
    }
}
