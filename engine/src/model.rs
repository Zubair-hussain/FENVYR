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
    pub fn start(file: &ModelFile, progress: &dyn Fn(&str)) -> Result<Model> {
        let exe = which("llama-server").with_context(|| format!("llama-server is missing. Run {} once (see docs/INSTALL.md)", crate::proc::SETUP))?;
        let gpu = std::env::var("FENVYR_GPU_LAYERS").unwrap_or_else(|_| "99".into());
        progress(&format!("loading {}", file.name));
        match Self::launch(&exe, file, &gpu) {
            Ok(m) => Ok(m),
            // A graphics card that is too small or has an old driver fails here.
            Err(_) if gpu != "0" => { progress("the graphics card could not load it, using the processor"); Self::launch(&exe, file, "0") }
            Err(e) => Err(e),
        }
    }

    fn launch(exe: &std::path::Path, file: &ModelFile, gpu: &str) -> Result<Model> {
        let port = std::net::TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
        let key = random_key();
        let mut cmd = Command::new(exe);
        // The key goes through the environment: arguments are visible to other programs.
        cmd.args(["--host", "127.0.0.1", "--port", &port.to_string(), "-c", &CONTEXT.to_string(), "-ngl", gpu, "-np", "1", "--no-webui", "-m"]).arg(&file.path)
            .env("LLAMA_API_KEY", &key).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        // A larger model leaves less room for its memory of the conversation, so that is packed.
        if file.bytes > 2_000_000_000 { cmd.args(["-fa", "on", "-ctk", "q8_0", "-ctv", "q8_0"]); }
        if gpu != "0" { if let Some(d) = device(exe) { cmd.args(["--device", &d]); } }
        no_window(&mut cmd);
        let child = cmd.spawn().context("cannot start llama-server")?;
        let job = tie_to_us(&child);
        let agent = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(5)).timeout_read(Duration::from_secs(180)).build();
        let mut m = Model { child, _job: job, port, key, name: file.name.clone(), agent };
        let start = Instant::now();
        loop {
            if m.agent.get(&format!("http://127.0.0.1:{port}/health")).call().is_ok() { return Ok(m); }
            if let Some(s) = m.child.try_wait()? { bail!("the model server stopped while loading ({s})"); }
            if start.elapsed() > Duration::from_secs(120) { bail!("the model took longer than 2 minutes to load"); }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// Sends a chat and calls `on` with each piece of text as it arrives.
    pub fn chat(&self, messages: &[(&str, String)], temperature: f32, max_tokens: usize, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, Usage)> {
        self.chat_with(messages, temperature, max_tokens, json!({}), cancel, on)
    }

