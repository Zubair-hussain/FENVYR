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

