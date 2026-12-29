//! The local model. llama-server runs on this computer, on a random port that
//! only accepts connections from this machine and only with a random key.

use crate::proc::{app_dir, no_window, run, tie_to_us, which, Job};
use anyhow::{anyhow, bail, Context, Result};
use serde::Serialize;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Serialize, Clone, Debug)]
pub struct ModelFile { pub name: String, pub path: PathBuf, pub bytes: u64 }

/// Installed models, smallest first.
pub fn installed() -> Vec<ModelFile> {
