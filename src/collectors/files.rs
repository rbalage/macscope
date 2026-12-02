use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub bytes: u64,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FilesData {
    pub root: String,
    pub entries: Vec<FileEntry>,
    pub total_bytes: u64,
    pub error: Option<String>,
    pub generation: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedScan {
    pub data: FilesData,
    pub scanned_at: u64,
}

pub type FilesCache = HashMap<String, CachedScan>;

fn cache_file() -> Option<PathBuf> {
    Some(dirs::cache_dir()?.join("macscope").join("files.json"))
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Load the persistent directory index. Entries older than a week are dropped.
pub fn load_cache() -> FilesCache {
    let Some(path) = cache_file() else {
        return FilesCache::new();
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return FilesCache::new();
    };
    let cache: FilesCache = serde_json::from_str(&text).unwrap_or_default();
    let now = unix_now();
    cache
        .into_iter()
        .filter(|(_, entry)| now.saturating_sub(entry.scanned_at) < 7 * 24 * 3600)
        .collect()
}

/// Persist the index, keeping the 32 most recently scanned directories.
pub fn save_cache(cache: &FilesCache) {
    let Some(path) = cache_file() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut entries: Vec<_> = cache.iter().collect();
    entries.sort_by_key(|(_, entry)| std::cmp::Reverse(entry.scanned_at));
    let trimmed: FilesCache = entries
        .into_iter()
        .take(32)
        .map(|(key, entry)| (key.clone(), entry.clone()))
        .collect();
    if let Ok(text) = serde_json::to_string(&trimmed) {
        let _ = std::fs::write(path, text);
    }
}

/// Directory listing fallback for paths where du returns no size rows
/// (permission problems, symlinked roots or unusual filesystems).
fn fallback_entries(root: &Path) -> Vec<FileEntry> {
    let Ok(read) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    read.flatten()
        .map(|item| {
            let path = item.path();
            let bytes = item.metadata().map(|m| m.len()).unwrap_or(0);
            FileEntry {
                name: path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.display().to_string()),
                path: path.display().to_string(),
                bytes,
                is_dir: path.is_dir(),
            }
        })
        .collect()
}

pub fn scan(root: &Path, generation: u64, pid_slot: &Arc<AtomicI32>) -> FilesData {
    if !root.exists() {
        return FilesData {
            root: root.display().to_string(),
            error: Some("path does not exist".into()),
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
                error: Some(format!("du error: {err}")),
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
                error: Some(format!("du error: {err}")),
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
    if entries.is_empty() {
        entries = fallback_entries(root);
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.bytes));
    }
    entries.truncate(500);

    let error = if entries.is_empty() && !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Some(if stderr.trim().is_empty() {
            "scan returned no results (permissions?)".into()
        } else {
            stderr.lines().next().unwrap_or("du error").to_string()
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
