//! Pictures and videos, made on this computer.
//!
//! Pictures: FLUX.2 klein through stable-diffusion.cpp. It draws, and it edits
//! a picture you already have. Videos: several pictures with camera moves,
//! captions and fades, joined by ffmpeg. They are not generated motion: that
//! needs a far larger graphics card than this program is written for.

use crate::proc::{app_dir, end_group, home, no_window, own_group, tie_to_us, which};
use anyhow::{bail, Context, Result};
use regex::Regex;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

type Progress<'a> = &'a (dyn Fn(&str) + Sync);

pub struct Kit { exe: PathBuf, draw: PathBuf, vae: PathBuf, text: PathBuf }

fn first(dir: &Path, wanted: impl Fn(&str) -> bool) -> Option<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file() && wanted(&p.file_name().unwrap_or_default().to_string_lossy().to_lowercase())).collect();
    v.sort();
    v.pop()
}

