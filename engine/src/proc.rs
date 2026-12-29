//! Running external tools with a time limit, and finding where they live.

use anyhow::{Context, Result};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub struct Output { pub ok: bool, pub stdout: String, pub stderr: String, pub timed_out: bool }

/// Looks on PATH, then in the default install folders of the Rust and Go
/// toolchains, which are often installed without being added to PATH.
pub fn which(tool: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) { format!("{tool}.exe") } else { tool.to_string() };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if let Some(h) = home() {
        dirs.push(h.join(".cargo/bin"));
        if let Ok(rd) = std::fs::read_dir(h.join("sdk")) { dirs.extend(rd.flatten().map(|e| e.path().join("bin"))); }
    }
    dirs.push(app_dir().join("runtime"));
    dirs.push("C:/Program Files/Go/bin".into());
    // A program started from the Mac desktop does not get the PATH of the terminal.
    dirs.extend(["/usr/local/go/bin", "/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    // Relative PATH entries are skipped: they would resolve inside the project
    // being checked, which could then supply its own "node.exe".
    dirs.into_iter().filter(|d| d.is_absolute()).map(|d| d.join(&exe)).find(|p| p.is_file())
}

