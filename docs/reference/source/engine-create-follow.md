# follow in engine/src/create.rs

[Documentation](../README.md) · Source reference

Runs a program, passing on each line it prints. Stops when asked to.

## Signature

```
fn follow(cmd: &mut Command, kind: Kind, limit: Duration, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<()>
```

## Source

```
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
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)

[engine/src/create.rs, lines 95 to 138](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L95-L138)

## See also

- [engine/src/create.rs](../source/engine-create.md)
