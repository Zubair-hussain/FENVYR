# film in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn film(shots: &[Shot], seconds: f64, out: &Path, music: Option<&Path>, cancel: &AtomicBool, progress: Progress) -> Result<()>
```

## Source

```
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
```

[engine/src/create.rs, lines 237 to 288](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L237-L288)

## See also

- [engine/src/create.rs](../source/engine-create.md)
