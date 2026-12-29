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
    let mut v: Vec<ModelFile> = std::fs::read_dir(app_dir().join("models")).into_iter().flatten().flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "gguf"))
        .map(|e| ModelFile { name: e.path().file_stem().unwrap_or_default().to_string_lossy().into(), bytes: e.metadata().map_or(0, |m| m.len()), path: e.path() }).collect();
    v.sort_by_key(|m| m.bytes);
    v
}

pub struct Model { child: Child, _job: Option<Job>, port: u16, key: String, pub name: String, agent: ureq::Agent }
impl Drop for Model { fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); } }

#[derive(Default, Clone, Copy, Debug, Serialize)]
pub struct Usage { pub tokens: u64, pub seconds: f64 }

pub const CONTEXT: usize = 8192;

/// Code questions go to a coding model, everything else to a general one.
/// With only one kind installed, that one answers both.
pub fn best(code: bool) -> Option<ModelFile> {
    let all = installed();
    all.iter().rev().find(|m| m.name.to_lowercase().contains("cod") == code).or(all.last()).cloned()
}

impl Model {
