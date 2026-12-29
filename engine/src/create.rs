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

pub fn kit() -> Result<Kit> {
    let missing = format!("pictures are not set up yet. Run {} {} once (5.3 GB)", crate::proc::SETUP, if cfg!(windows) { "-Create" } else { "--create" });
    let missing = || missing.clone();
    let m = app_dir().join("models");
    let exe = app_dir().join("runtime-image").join(if cfg!(windows) { "sd-cli.exe" } else { "sd-cli" });
    Ok(Kit {
        exe: if exe.is_file() { exe } else { which("sd-cli").with_context(missing)? },
        draw: first(&m.join("image"), |n| n.contains("klein") && n.ends_with(".gguf")).with_context(missing)?,
        vae: first(&m.join("image"), |n| n.contains("vae")).with_context(missing)?,
        text: first(&m, |n| n.contains("qwen3-4b") && n.ends_with(".gguf")).with_context(missing)?,
    })
}

/// Where everything made here is kept: ~/Fenvyr.
pub fn gallery() -> PathBuf { std::env::var_os("FENVYR_GALLERY").map(PathBuf::from).or_else(|| home().map(|h| h.join("Fenvyr"))).unwrap_or_else(|| "Fenvyr".into()) }

/// A free file name made from the first words of the request.
pub fn name_for(text: &str, ext: &str) -> Result<PathBuf> {
    let slug: String = text.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let slug = slug.split('-').filter(|w| !w.is_empty()).take(6).collect::<Vec<_>>().join("-");
    let slug: String = if slug.is_empty() { "picture".into() } else { slug.chars().take(60).collect() };
    std::fs::create_dir_all(gallery())?;
    Ok((1..).map(|i| gallery().join(if i == 1 { format!("{slug}.{ext}") } else { format!("{slug}-{i}.{ext}") })).find(|p| !p.exists()).unwrap())
}

pub fn newest_picture() -> Option<PathBuf> {
    std::fs::read_dir(gallery()).ok()?.flatten().map(|e| e.path()).filter(|p| is_picture(p)).max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
}

pub fn is_picture(p: &Path) -> bool { p.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg")) }

pub fn size(shape: &str) -> Result<(u32, u32)> {
    Ok(match shape { "" | "wide" => (1280, 720), "tall" => (720, 1280), "square" => (1024, 1024), s => bail!("the shape {s} is not known. Choose wide, tall or square") })
}

/// The shape at the end of a wish: "a lighthouse, tall" or "a cat, 4k, square".
pub fn shape_in(text: &str) -> &'static str {
    static SHAPE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i),\s*(wide|tall|square)\s*(?:,\s*4k\s*)?$").unwrap());
    SHAPE.captures(text).map_or("", |m| match m[1].to_lowercase().as_str() { "tall" => "tall", "square" => "square", _ => "wide" })
}

/// Width and height, from the first bytes of a PNG or JPEG.
pub fn dimensions(p: &Path) -> Result<(u32, u32)> {
    let mut b = vec![];
    std::fs::File::open(p).with_context(|| format!("cannot open {}", p.display()))?.take(1 << 20).read_to_end(&mut b)?;
    let be = |i: usize, n: usize| b.get(i..i + n).map(|s| s.iter().fold(0u32, |a, x| a << 8 | *x as u32));
    let got = if b.starts_with(b"\x89PNG") { be(16, 4).zip(be(20, 4)) } else if b.starts_with(&[0xff, 0xd8]) {
        let mut i = 2;
        loop {
            let (Some(m), Some(n)) = (be(i, 2), be(i + 2, 2)) else { break None };
            if matches!(m, 0xffc0..=0xffcf) && !matches!(m, 0xffc4 | 0xffc8 | 0xffcc) { break be(i + 7, 2).zip(be(i + 5, 2)); }
            if m & 0xff00 != 0xff00 || n < 2 { break None; }
            i += 2 + n as usize;
        }
    } else { None };
    got.filter(|(w, h)| *w > 0 && *h > 0).with_context(|| format!("{} is not a PNG or JPEG picture", p.display()))
}

/// The closest size of about one megapixel with the same shape.
fn fit(w: u32, h: u32) -> (u32, u32) {
    let k = (921_600.0 / (w as f64 * h as f64)).sqrt();
    let r = |x: u32| (((x as f64 * k) / 16.0).round() as u32 * 16).clamp(256, 2048);
    (r(w), r(h))
}

/// Runs a program, passing on each line it prints. Stops when asked to.
fn follow(cmd: &mut Command, limit: Duration, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<()> {
    let name = Path::new(cmd.get_program()).file_stem().unwrap_or_default().to_string_lossy().into_owned();
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    no_window(cmd);
    own_group(cmd);
    let mut child = cmd.spawn().with_context(|| format!("cannot start {name}"))?;
    let _job = tie_to_us(&child);
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let pipes: [Box<dyn Read + Send>; 2] = [Box::new(child.stdout.take().unwrap()), Box::new(child.stderr.take().unwrap())];
    for mut p in pipes {
        let tx = tx.clone();
        std::thread::spawn(move || {
            // Progress bars end their lines with \r, so read_line would miss them.
            let (mut buf, mut line) = ([0u8; 4096], vec![]);
            while let Ok(n) = p.read(&mut buf) {
                if n == 0 { break; }
                for &b in &buf[..n] { if b == b'\n' || b == b'\r' { if !line.is_empty() && tx.send(String::from_utf8_lossy(&line).into_owned()).is_err() { return; } line.clear(); } else { line.push(b); } }
            }
            if !line.is_empty() { let _ = tx.send(String::from_utf8_lossy(&line).into_owned()); }
        });
    }
    drop(tx);
    let (start, mut last) = (Instant::now(), std::collections::VecDeque::new());
    let mut stop = |why: &str| { end_group(&child); let _ = child.kill(); let _ = child.wait(); anyhow::anyhow!("{why}") };
    loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(l) => { on(&l); last.push_back(l); if last.len() > 12 { last.pop_front(); } }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            Err(_) => {}
        }
        if cancel.load(Ordering::Relaxed) { return Err(stop("stopped")); }
        if start.elapsed() > limit { return Err(stop(&format!("{name} took longer than {} minutes", limit.as_secs() / 60))); }
    }
    if !child.wait()?.success() {
        let why = last.iter().rev().find(|l| l.to_lowercase().contains("error") || l.contains("failed")).or(last.back()).cloned().unwrap_or_default();
        bail!("{name} failed: {}", why.trim().chars().take(300).collect::<String>());
    }
    Ok(())
}

pub struct Drawing<'a> { pub prompt: &'a str, pub size: (u32, u32), pub from: &'a [PathBuf], pub seed: i64, pub four_k: bool }

/// Draws a new picture, or changes the ones in `from`.
pub fn draw(k: &Kit, d: &Drawing, out: &Path, cancel: &AtomicBool, progress: Progress) -> Result<()> {
    static STEP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)/(\d+)\s+-\s+([\d.]+\s*(?:s/it|it/s))").unwrap());
