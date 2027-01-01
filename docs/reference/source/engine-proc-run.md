# run in engine/src/proc.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn run(cmd: &mut Command, dir: &Path, input: Option<&str>, limit: Duration) -> Result<Output>
```

## Source

```
pub fn run(cmd: &mut Command, dir: &Path, input: Option<&str>, limit: Duration) -> Result<Output> {
    let name = cmd.get_program().to_string_lossy().into_owned();
    cmd.current_dir(dir).stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    no_window(cmd);
    own_group(cmd);
    let mut child = cmd.spawn().with_context(|| format!("cannot start {name}"))?;
    let _job = tie_to_us(&child);
    let (mut so, mut se) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    let a = std::thread::spawn(move || { let mut b = vec![]; let _ = so.read_to_end(&mut b); b });
    let b = std::thread::spawn(move || { let mut b = vec![]; let _ = se.read_to_end(&mut b); b });
    if let (Some(text), Some(mut si)) = (input, child.stdin.take()) {
        let text = text.to_string();
        std::thread::spawn(move || { let _ = si.write_all(text.as_bytes()); });
    }
    let start = Instant::now();
    let mut timed_out = false;
    let ok = loop {
        if let Some(s) = child.try_wait()? { break s.success(); }
        if start.elapsed() > limit { timed_out = true; break false; }
        std::thread::sleep(Duration::from_millis(10));
    };
    if timed_out {
        // Grandchildren must end too, or they keep the pipes open.
        drop(_job);
        end_group(&child);
        let _ = child.kill();
        let _ = child.wait();
    }
    let text = |h: std::thread::JoinHandle<Vec<u8>>| String::from_utf8_lossy(&h.join().unwrap_or_default()).into_owned();
    Ok(Output { ok, stdout: text(a), stderr: text(b), timed_out })
}
```

[engine/src/proc.rs, lines 38 to 68](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs#L38-L68)

## See also

- [engine/src/proc.rs](../source/engine-proc.md)
