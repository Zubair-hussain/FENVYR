//! What the watchdog did, in `~/.fenvyr/logs/watchdog.log`, one JSON object a line.
//!
//! An entry can only hold numbers and words written in this program. A question,
//! a piece of code or the name of a file does not fit into one, so none can be
//! written by mistake. The log stays on this computer and never grows above 1 MB.

use crate::proc::app_dir;
use serde::Serialize;
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MOST: u64 = 512 * 1024;

#[derive(Serialize, Clone, Copy, Debug)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Entry {
    /// Work that took a while, with the highest values seen.
    Done { work: &'static str, seconds: u64, cpu_top: Option<u32>, gpu_top: Option<u32>, gpu_average: Option<u32>, heat_top: Option<u32>, rested_percent: u32 },
    /// A circuit opened and the work was ended.
    Stopped { work: &'static str, circuit: &'static str, value: Option<u32> },
    /// Work was not started.
    Refused { work: &'static str, circuit: &'static str, value: Option<u32> },
    /// Work waited for the computer to cool down.
    Cooled { seconds: u64, heat: Option<u32> },
    /// Settings that look like secrets were hidden from a program.
    SecretsHidden { count: usize },
    /// A question went to a cloud model that the person chose.
    Sent { model: &'static str, bytes: usize, hidden: usize },
    /// The system did not accept the limit for the processor.
    NoProcessorLimit,
}

pub fn folder() -> PathBuf { app_dir().join("logs") }
pub fn file() -> PathBuf { folder().join("watchdog.log") }

/// A log that cannot be written must not stop the work. Tests leave your log alone.
pub fn write(e: Entry) { if !cfg!(test) { let _ = write_to(&folder(), e, MOST); } }

fn write_to(dir: &Path, e: Entry, most: u64) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?; }
    let f = dir.join("watchdog.log");
    if f.metadata().is_ok_and(|m| m.len() > most) { std::fs::rename(&f, dir.join("watchdog.old.log"))?; }
    let mut v = serde_json::to_value(e)?;
    v["at"] = date(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())).into();
    // One write for the whole line, so two engines cannot mix theirs.
    std::fs::OpenOptions::new().create(true).append(true).open(&f)?.write_all(format!("{v}\n").as_bytes())
}

/// The newest entries, newest first.
pub fn recent(n: usize) -> Vec<Value> {
    std::fs::read_to_string(file()).unwrap_or_default().lines().rev().filter_map(|l| serde_json::from_str(l).ok()).take(n).collect()
}

/// Seconds since 1970 as `2027-01-01T12:30:00Z`.
fn date(s: u64) -> String {
    let z = (s / 86400) as i64 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", yoe + era * 400 + (m <= 2) as i64, s / 3600 % 24, s / 60 % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn dates_are_right() {
        assert_eq!(date(0), "1970-01-01T00:00:00Z");
        assert_eq!(date(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(date(1_798_761_599), "2026-12-31T23:59:59Z");
    }
    #[test] fn the_log_stays_small() {
        let d = tempfile::tempdir().unwrap();
        for _ in 0..200 { write_to(d.path(), Entry::SecretsHidden { count: 2 }, 1000).unwrap(); }
        let sizes: Vec<u64> = std::fs::read_dir(d.path()).unwrap().flatten().map(|e| e.metadata().unwrap().len()).collect();
        assert_eq!(sizes.len(), 2);
        assert!(sizes.iter().all(|s| *s < 1200), "{sizes:?}");
        let text = std::fs::read_to_string(d.path().join("watchdog.log")).unwrap();
        assert!(text.lines().all(|l| serde_json::from_str::<Value>(l).is_ok_and(|v| v["event"] == "secrets_hidden" && v["count"] == 2)));
    }
}
