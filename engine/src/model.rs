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
            if m.agent.get(&format!("http://127.0.0.1:{port}/health")).call().is_ok() { break; }
            if let Some(s) = m.child.try_wait()? { bail!("the model server stopped while loading ({s})"); }
            if start.elapsed() > Duration::from_secs(120) { bail!("the model took longer than 2 minutes to load"); }
            std::thread::sleep(Duration::from_millis(100));
        }
        // A full graphics card loads a model and then fails at the first question, so one is asked here.
        if gpu != "0" { m.chat_with(&[("user", "word ".repeat(150))], 0.0, 1, json!({}), &AtomicBool::new(false), &mut |_| {})?; }
        Ok(m)
    }

    /// Sends a chat and calls `on` with each piece of text as it arrives.
    pub fn chat(&self, messages: &[(&str, String)], temperature: f32, max_tokens: usize, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, Usage)> {
        self.chat_with(messages, temperature, max_tokens, json!({}), cancel, on)
    }

    /// `extra` adds request settings, such as a JSON schema the answer must follow.
    pub fn chat_with(&self, messages: &[(&str, String)], temperature: f32, max_tokens: usize, extra: Value, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, Usage)> {
        let mut body = json!({ "messages": messages.iter().map(|(r, c)| json!({ "role": r, "content": c })).collect::<Vec<_>>(),
            "temperature": temperature, "max_tokens": max_tokens, "seed": 7, "stream": true, "cache_prompt": true });
        for (k, v) in extra.as_object().into_iter().flatten() { body[k] = v.clone(); }
        let start = Instant::now();
        let res = self.agent.post(&format!("http://127.0.0.1:{}/v1/chat/completions", self.port))
            .set("Authorization", &format!("Bearer {}", self.key)).set("Content-Type", "application/json").send_string(&body.to_string())
            .map_err(|e| match e { ureq::Error::Status(c, r) => anyhow!("the model refused the request ({c}): {}", r.into_string().unwrap_or_default()), e => anyhow!("the model server is not answering: {e}") })?;
        let (mut out, mut tokens) = (String::new(), 0);
        for line in BufReader::new(res.into_reader()).lines() {
            if cancel.load(Ordering::Relaxed) { bail!("stopped"); }
            let line = line.context("the model stopped in the middle of an answer")?;
            let Some(data) = line.strip_prefix("data: ") else { continue };
            if data == "[DONE]" { break; }
            if let Some(t) = piece(data)? { tokens += 1; out.push_str(&t); on(&t); }
        }
        Ok((out, Usage { tokens, seconds: start.elapsed().as_secs_f64() }))
    }
}

/// The next words of an answer. A server that fails in the middle says so here.
fn piece(data: &str) -> Result<Option<String>> {
    let v: Value = serde_json::from_str(data).unwrap_or_default();
    if !v["error"].is_null() { bail!("the model could not answer ({}). Other programs may be using the graphics card: close some, or set FENVYR_GPU_LAYERS=0", v["error"]["message"].as_str().unwrap_or("unknown reason").trim_end_matches('.')); }
    Ok(v["choices"][0]["delta"]["content"].as_str().map(String::from))
}

/// Laptops often list a slow built-in graphics chip first. On the machine this
/// was written on, the separate card was five times faster at writing text.
fn device(exe: &std::path::Path) -> Option<String> {
    if let Ok(d) = std::env::var("FENVYR_DEVICE") { return Some(d); }
    let o = run(Command::new(exe).arg("--list-devices"), std::path::Path::new("."), None, Duration::from_secs(20)).ok()?;
    pick_device(&format!("{}\n{}", o.stdout, o.stderr))
}

fn pick_device(list: &str) -> Option<String> {
    list.lines().filter_map(|l| l.trim().split_once(": "))
        .find(|(id, name)| !id.contains(' ') && ["NVIDIA", "GeForce", "Radeon RX", "Radeon Pro", "Arc(TM)"].iter().any(|k| name.contains(k)))
        .map(|(id, _)| id.to_string())
}

fn random_key() -> String {
    // RandomState is seeded by the operating system's random source.
    use std::hash::{BuildHasher, Hasher};
    (0..4).map(|i| { let mut h = std::collections::hash_map::RandomState::new().build_hasher(); h.write_u32(i); format!("{:016x}", h.finish()) }).collect()
}

/// The code from a reply: the first fenced block, or everything if unfenced.
pub fn code_block(reply: &str) -> Option<String> {
    let Some(a) = reply.find("```") else { return (!reply.trim().is_empty()).then(|| reply.trim_end().to_string()) };
    let body = &reply[a + 3..];
    let body = &body[body.find('\n')? + 1..];
    Some(body[..body.find("\n```").or_else(|| body.find("```"))?].to_string())
}

#[cfg(test)]
mod tests {
    use super::{code_block, pick_device, piece};
    #[test] fn a_failing_model_is_not_an_empty_answer() {
        assert_eq!(piece(r#"{"choices":[{"delta":{"content":"Hi"}}]}"#).unwrap().as_deref(), Some("Hi"));
        assert_eq!(piece(r#"{"choices":[{"delta":{"role":"assistant","content":null}}]}"#).unwrap(), None);
        assert!(piece(r#"{"error":{"code":500,"message":"Compute error.","type":"server_error"}}"#).unwrap_err().to_string().contains("(Compute error)"));
    }
    #[test] fn the_separate_graphics_card_wins() {
        let l = "Available devices:\n  Vulkan0: Intel(R) HD Graphics 630 (8117 MiB)\n  Vulkan1: NVIDIA GeForce GTX 1050 (4234 MiB)\n";
        assert_eq!(pick_device(l).as_deref(), Some("Vulkan1"));
        assert_eq!(pick_device("Available devices:\n  Vulkan0: Intel(R) HD Graphics\n"), None);
    }
    #[test] fn code_is_taken_out_of_replies() {
        assert_eq!(code_block("Sure:\n```rust\n  a\nb\n```\nDone").unwrap(), "  a\nb");
        assert_eq!(code_block("```\n```").unwrap(), "");
        assert_eq!(code_block("x = 1\n").unwrap(), "x = 1");
        assert!(code_block("```rust\ncut off").is_none());
        assert!(code_block("  ").is_none());
    }
}
