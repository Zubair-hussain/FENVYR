# draw in engine/src/create.rs

[Documentation](../README.md) · Source reference

Draws a new picture, or changes the ones in `from`.

## Signature

```
pub fn draw(k: &Kit, d: &Drawing, out: &Path, cancel: &AtomicBool, progress: Progress) -> Result<()>
```

## Source

```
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
```

[engine/src/create.rs, lines 143 to 188](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L143-L188)

## See also

- [engine/src/create.rs](../source/engine-create.md)
