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
