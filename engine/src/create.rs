//! Pictures and videos, made on this computer.
//!
//! Pictures: FLUX.2 klein through stable-diffusion.cpp. It draws, and it edits
//! a picture you already have. Videos: several pictures with camera moves,
//! captions and fades, joined by ffmpeg. They are not generated motion: that
//! needs a far larger graphics card than this program is written for.

use crate::proc::{app_dir, end_group, home, no_window, own_group, tie_to_us, which};
use crate::watchdog::{self, Kind};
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
fn follow(cmd: &mut Command, kind: Kind, limit: Duration, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<()> {
    let name = Path::new(cmd.get_program()).file_stem().unwrap_or_default().to_string_lossy().into_owned();
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    watchdog::hide_secrets(cmd);
    no_window(cmd);
    own_group(cmd);
    let mut child = cmd.spawn().with_context(|| format!("cannot start {name}"))?;
    let _job = tie_to_us(&child);
    let guard = watchdog::guard(&child, kind, true);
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
        if let Some(why) = guard.stopped() { return Err(stop(why)); }
        if cancel.load(Ordering::Relaxed) { return Err(stop("stopped")); }
        if start.elapsed() > limit + guard.rested() { return Err(stop(&format!("{name} took longer than {} minutes", limit.as_secs() / 60))); }
    }
    let ended = child.wait()?;
    if let Some(why) = guard.stopped() { bail!("{why}"); }
    if !ended.success() {
        let why = last.iter().rev().find(|l| l.to_lowercase().contains("error") || l.contains("failed")).or(last.back()).cloned().unwrap_or_default();
        bail!("{name} failed: {}", why.trim().chars().take(300).collect::<String>());
    }
    Ok(())
}

pub struct Drawing<'a> { pub prompt: &'a str, pub size: (u32, u32), pub from: &'a [PathBuf], pub seed: i64, pub four_k: bool }

/// Draws a new picture, or changes the ones in `from`.
pub fn draw(k: &Kit, d: &Drawing, out: &Path, cancel: &AtomicBool, progress: Progress) -> Result<()> {
    static STEP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)/(\d+)\s+-\s+([\d.]+\s*(?:s/it|it/s))").unwrap());
    let part = out.with_extension("part.png");
    let device = backend(&k.exe);
    // Windows resets a card that hangs. A second try then hands work over one piece
    // at a time and leaves 0.9 GB of the card's memory to other programs.
    for turn in 0..2 {
        watchdog::before(Kind::Draw, cancel, &|s| progress(s))?;
        let mut c = Command::new(&k.exe);
        if turn > 0 { c.env("GGML_VK_SERIALIZE_SUBMISSIONS", "1").env("GGML_VK_DISABLE_ASYNC", "1"); }
        c.arg("--diffusion-model").arg(&k.draw).arg("--vae").arg(&k.vae).arg("--llm").arg(&k.text)
            .args(["--cfg-scale", "1.0", "--steps", "4", "--offload-to-cpu", "--diffusion-fa", "--vae-tiling", "-W", &d.size.0.to_string(), "-H", &d.size.1.to_string(), "-s", &d.seed.to_string()]);
        if turn > 0 { c.args(["--disable-prefetch", "--max-vram", "-0.9"]); }
        if let Some(b) = &device { c.args(["--backend", b]); }
        for f in d.from { c.arg("-r").arg(f); }
        c.arg("-p").arg(d.prompt).arg("-o").arg(&part);
        progress(if turn > 0 { "trying again, more gently" } else if d.from.is_empty() { "loading the picture model" } else { "reading the picture" });
        let drawn = std::cell::Cell::new(false);
        let r = follow(&mut c, Kind::Draw, Duration::from_secs(1800), cancel, &mut |l| {
            if l.contains("sampling started") { progress("drawing, step 1 of 4"); }
            // Loading and the tiles of the finished picture print the same kind of line.
            if let Some(m) = STEP.captures(l) {
                // A line comes when a step is done, so the next one is running.
                if &m[2] == "4" { match &m[1] { "1" => progress("drawing, step 2 of 4"), "2" => progress("drawing, step 3 of 4"), "3" => progress("drawing, step 4 of 4"), _ => drawn.set(true) } }
                else if drawn.get() { progress(&format!("turning it into pixels, {} of {}", &m[1], &m[2])); }
            }
        });
        let Err(e) = r else { break };
        let _ = std::fs::remove_file(&part);
        if !card_stopped(&e.to_string()) || cancel.load(Ordering::Relaxed) { return Err(e); }
        if turn > 0 { bail!("the graphics card stopped twice while drawing. Close other programs that use it, such as games, videos and browser tabs, and try again. If it keeps stopping, restart the computer"); }
        progress("the graphics card stopped, waiting a moment");
        std::thread::sleep(Duration::from_secs(6));
    }
    settle();
    if !part.is_file() { bail!("the picture model finished without writing a picture"); }
    if d.four_k {
        progress("enlarging to 4K");
        let long = if d.size.0 >= d.size.1 { "3840:-2" } else { "-2:3840" };
        let big = out.with_extension("4k.png");
        follow(Command::new(ffmpeg()?).args(["-y", "-loglevel", "error", "-i"]).arg(&part).args(["-vf", &format!("scale={long}:flags=lanczos,unsharp=5:5:0.45:5:5:0"), "-frames:v", "1"]).arg(&big), Kind::Tool, Duration::from_secs(120), cancel, &mut |_| {})?;
        std::fs::rename(&big, out)?;
        let _ = std::fs::remove_file(&part);
    } else { std::fs::rename(&part, out)?; }
    Ok(())
}

/// Gives the driver time to free the memory of one model before the next one
/// asks for it. Changing at once has crashed an old driver.
pub fn settle() { std::thread::sleep(Duration::from_secs(3)); }

/// `the way home --pictures a.png,b.png` is a text and a list.
pub fn pictures_in(text: &str) -> (&str, Option<&str>) {
    match text.split_once("--pictures") {
        Some((t, list)) if !list.trim().is_empty() => (if t.trim().is_empty() { "my video" } else { t.trim() }, Some(list.trim())),
        _ => (text, None),
    }
}

/// The driver was reset, or the card ran out of memory. Another try can work.
fn card_stopped(why: &str) -> bool {
    ["DeviceLost", "device lost", "deadlock would occur", "OutOfDeviceMemory", "graph execution failed", "compute failed", "failed to allocate"].iter().any(|w| why.contains(w))
}

/// The separate graphics card, when there is one.
fn backend(exe: &Path) -> Option<String> {
    if let Ok(d) = std::env::var("FENVYR_IMAGE_DEVICE") { return Some(d); }
    let o = crate::proc::run(Command::new(exe).arg("--list-devices"), Path::new("."), None, Duration::from_secs(20)).ok()?;
    pick(&o.stdout)
}
fn pick(list: &str) -> Option<String> {
    list.lines().filter_map(|l| l.trim().split_once('\t')).find(|(_, n)| ["NVIDIA", "GeForce", "Radeon RX", "Radeon Pro", "Arc(TM)"].iter().any(|k| n.contains(k))).map(|(d, _)| d.to_string())
}

fn ffmpeg() -> Result<PathBuf> { which("ffmpeg").context("videos and 4K need ffmpeg, which is not installed. Get it from https://ffmpeg.org") }

fn font() -> Option<PathBuf> {
    ["C:/Windows/Fonts/seguisb.ttf", "C:/Windows/Fonts/arialbd.ttf", "/System/Library/Fonts/Supplemental/Arial Bold.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans-Bold.ttf"].iter().map(PathBuf::from).find(|p| p.is_file())
}

pub struct Shot { pub picture: PathBuf, pub caption: String }

/// The camera slowly moves in, out, left or right, a different way each time.
fn camera(i: usize, frames: u32) -> String {
    let p = format!("(1-cos(PI*on/{frames}))/2");
    let (z, x, y) = match i % 4 {
        0 => (format!("1+0.14*{p}"), "(iw-iw/zoom)/2".to_string(), "(ih-ih/zoom)/2".to_string()),
        1 => ("1.14".into(), format!("(iw-iw/zoom)*{p}"), "(ih-ih/zoom)/2".into()),
        2 => (format!("1.14-0.14*{p}"), "(iw-iw/zoom)/2".into(), "(ih-ih/zoom)/2".into()),
        _ => ("1.14".into(), format!("(iw-iw/zoom)*(1-{p})"), "(ih-ih/zoom)/3".into()),
    };
    format!("zoompan=z='{z}':x='{x}':y='{y}':d={frames}")
}

pub fn film(shots: &[Shot], seconds: f64, out: &Path, music: Option<&Path>, cancel: &AtomicBool, progress: Progress) -> Result<()> {
    if shots.is_empty() { bail!("a video needs at least one picture"); }
    watchdog::before(Kind::Tool, cancel, &|s| progress(s))?;
    const FPS: f64 = 30.0;
    let (w, h) = dimensions(&shots[0].picture)?;
    let (w, h) = if w > h { (1920, 1080) } else if h > w { (1080, 1920) } else { (1080, 1080) };
    let n = shots.len();
    let fade = if n > 1 { 0.7 } else { 0.0 };
    let each = (seconds + fade * (n as f64 - 1.0)) / n as f64;
    if each < fade * 2.0 + 0.5 { bail!("{seconds:.0} seconds is too short for {n} pictures"); }
    let frames = (each * FPS).round() as u32;
    let each = frames as f64 / FPS;
    // Caption text goes through files, so no character in it can end the filter early.
    let tmp = out.with_extension("parts");
    std::fs::create_dir_all(&tmp)?;
    let esc = |p: &Path| p.to_string_lossy().replace('\\', "/").replace(':', "\\:").replace('\'', "\\'");
    let (mut c, mut g) = (Command::new(ffmpeg()?), String::new());
    c.args(["-y", "-loglevel", "error", "-stats", "-nostdin"]);
    for (i, s) in shots.iter().enumerate() {
        c.arg("-i").arg(&s.picture);
        // Moving across a picture twice as large keeps slow moves free of shaking.
        g += &format!("[{i}:v]scale={}:{}:force_original_aspect_ratio=increase:flags=lanczos,crop={}:{},{}:s={w}x{h}:fps=30,setsar=1", w * 2, h * 2, w * 2, h * 2, camera(i, frames));
        if let (false, Some(f)) = (s.caption.trim().is_empty(), font()) {
            let t = tmp.join(format!("{i}.txt"));
            std::fs::write(&t, wrap(s.caption.trim(), if w > h { 44 } else { 24 }))?;
            g += &format!(",drawtext=fontfile='{}':textfile='{}':expansion=none:fontsize={}:fontcolor=white:line_spacing=12:shadowcolor=black@0.55:shadowx=0:shadowy=3:x={}:y=h-text_h-{}:alpha='min(1\\,max(0\\,(t-0.5)*2.5))'", esc(&f), esc(&t), 60, w / 16, h / 11);
        }
        g += &format!(",format=yuv420p[v{i}];");
    }
    let mut last = "v0".to_string();
    for i in 1..n {
        g += &format!("[{last}][v{i}]xfade=transition=fade:duration={fade}:offset={:.4}[x{i}];", i as f64 * (each - fade));
        last = format!("x{i}");
    }
    let total = each * n as f64 - fade * (n as f64 - 1.0);
    if let Some(m) = music { c.args(["-stream_loop", "-1", "-i"]).arg(m); g += &format!("[{n}:a]atrim=0:{total:.3},afade=t=in:d=0.6,afade=t=out:st={:.3}:d=1.6,loudnorm=I=-16:TP=-1.5[a];", (total - 1.6).max(0.0)); }
    let part = out.with_extension("part.mp4");
    c.args(["-filter_complex", g.trim_end_matches(';'), "-map", &format!("[{last}]")]);
    if music.is_some() { c.args(["-map", "[a]", "-c:a", "aac", "-b:a", "192k", "-ar", "48000"]); }
    c.args(["-t", &format!("{total:.3}"), "-c:v", "libx264", "-preset", "veryfast", "-crf", "18", "-pix_fmt", "yuv420p", "-movflags", "+faststart"]).arg(&part);
    let all = (total * FPS) as u32;
    static FRAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"frame=\s*(\d+)").unwrap());
    let mut shown = 0;
    let r = follow(&mut c, Kind::Tool, Duration::from_secs(1800), cancel, &mut |l| if let Some(m) = FRAME.captures(l) {
        let done = (m[1].parse::<u32>().unwrap_or(0) * 100 / all.max(1)).min(100);
        if done >= shown + 20 { shown = done; progress(&format!("filming, {done}%")); }
    });
    let _ = std::fs::remove_dir_all(&tmp);
    if let Err(e) = r { let _ = std::fs::remove_file(&part); return Err(e); }
    std::fs::rename(&part, out)?;
    Ok(())
}

fn wrap(s: &str, width: usize) -> String {
    let (mut out, mut n) = (String::new(), 0);
    for w in s.split_whitespace() {
        let l = w.chars().count();
        if n > 0 && n + 1 + l > width { out.push('\n'); n = 0; } else if n > 0 { out.push(' '); n += 1; }
        out += w;
        n += l;
    }
    out
}

pub fn edit_size(p: &Path) -> Result<(u32, u32)> { let (w, h) = dimensions(p)?; Ok(fit(w, h)) }

/// What a plain sentence asks for: a picture, a video, or neither.
pub fn wants(text: &str) -> Option<&'static str> {
    static ASK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\s*(?:please\s+|hey\s+|now\s+|can you\s+|could you\s+|i want you to\s+)*(?:make|create|draw|generate|paint|design|give me|show me)\b(.*)").unwrap());
    static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:component|function|class|code|script|react|css|html|api|endpoint|upload\w*|loader|tag|element|method|struct|module|button|page|parser|player|processing|resiz\w*)\b").unwrap());
    static VIDEO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:video|clip|film|movie|reel)s?\b").unwrap());
    static PICTURE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:image|picture|photo|drawing|painting|illustration|poster|wallpaper|logo|portrait|landscape)s?\b").unwrap());
    let rest = ASK.captures(text)?.get(1)?.as_str().to_string();
    if CODE.is_match(&rest) { return None; }
    if VIDEO.is_match(&rest) { return Some("video"); }
    (PICTURE.is_match(&rest) || Regex::new(r"(?i)^\s*(?:please\s+|can you\s+|could you\s+)*(?:draw|paint)\b").unwrap().is_match(text)).then_some("image")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sentences_go_to_the_right_place() {
        for (s, w) in [("make an image of a red fox", Some("image")), ("Please draw a cat in space", Some("image")), ("can you create a 30 second video about rain?", Some("video")),
            ("create an image upload component", None), ("make a function that parses video metadata", None), ("where is the image loaded?", None), ("what is a mutex?", None)] { assert_eq!(wants(s), w, "{s}"); }
    }
    #[test] fn sizes_are_read_and_fitted() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.png");
        let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        b.extend([0, 0, 15, 0, 0, 0, 8, 112, 8, 2]);
        std::fs::write(&p, &b).unwrap();
        assert_eq!(dimensions(&p).unwrap(), (3840, 2160));
        assert_eq!(edit_size(&p).unwrap(), (1280, 720));
        let j = d.path().join("a.jpg");
        std::fs::write(&j, [0xff, 0xd8, 0xff, 0xe0, 0, 4, 1, 2, 0xff, 0xc0, 0, 17, 8, 2, 0, 3, 0, 3]).unwrap();
        assert_eq!(dimensions(&j).unwrap(), (768, 512));
        std::fs::write(&p, "hello").unwrap();
        assert!(dimensions(&p).is_err());
    }
    #[test] fn long_captions_wrap() { assert_eq!(wrap("one two three four", 9), "one two\nthree\nfour"); }
    #[test]
    fn the_shape_can_be_said_at_the_end() {
        for (t, want) in [("a lighthouse, tall", "tall"), ("a cat, 4k, square", "square"), ("a cat, Wide, 4K", "wide"), ("a tall tree", ""), ("a tall, square tower at night", "")] { assert_eq!(shape_in(t), want, "{t}"); }
    }

    #[test]
    fn a_reset_graphics_card_is_recognised() {
        assert!(card_stopped("sd-cli failed: [E] flux graph execution failed on Vulkan1: vk::Device::waitSemaphores: ErrorDeviceLost"));
        assert!(card_stopped("sd-cli failed: [E] Vulkan1 scheduler cleanup failed: resource deadlock would occur"));
        assert!(card_stopped("sd-cli failed: [E] generate failed: line 59, column 14: diffusion compute failed"));
        assert!(!card_stopped("sd-cli failed: cannot open the file x.png"));
        assert!(!card_stopped("stopped"));
    }

    #[test]
    fn a_video_can_name_its_pictures() {
        assert_eq!(pictures_in("20s the way home --pictures a.png, b.png"), ("20s the way home", Some("a.png, b.png")));
        assert_eq!(pictures_in("--pictures a.png"), ("my video", Some("a.png")));
        assert_eq!(pictures_in("the way home"), ("the way home", None));
    }

    #[test] fn the_separate_card_draws() {
        assert_eq!(pick("Vulkan0\tIntel(R) HD Graphics 630\nVulkan1\tNVIDIA GeForce GTX 1050\nCPU\tIntel\n").as_deref(), Some("Vulkan1"));
        assert_eq!(pick("CPU\tIntel\n"), None);
    }
}
