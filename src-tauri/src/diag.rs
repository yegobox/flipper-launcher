//! `launcher.log` in the launcher's data folder: what a shortcut or pin did
//! (args, running?, spawn result, icon copy). Shortcuts start Atlas without a
//! window, so without this a click that does nothing leaves no trace.

use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

const MAX_BYTES: u64 = 256 * 1024;

static FILE: OnceLock<PathBuf> = OnceLock::new();

/// Set once at startup. Later calls are ignored.
pub fn init(dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let _ = FILE.set(dir.join("launcher.log"));
}

/// Append one line. Never fails the caller.
pub fn log(line: impl AsRef<str>) {
    let Some(path) = FILE.get() else {
        return;
    };
    // One generation of history: past the cap, the old log becomes .old.
    if std::fs::metadata(path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let _ = std::fs::rename(path, path.with_extension("log.old"));
    }
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(f, "{secs} {}", line.as_ref());
    }
}
