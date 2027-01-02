# curl in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

Sends one request. The answer comes line by line, and its last line is the status.

## Signature

```
fn curl(request: String) -> Result<(Ends, Receiver<String>)>
```

## Source

```
fn curl(request: String) -> Result<(Ends, Receiver<String>)> {
    let mut c = Command::new(which("curl").context("curl is needed for the cloud models. Install it with your package manager")?);
    // `-q` must come first: it leaves your own curl settings out.
    c.args(["-q", "-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    watchdog::hide_secrets(&mut c);
    helper(&mut c);
    let mut child = c.spawn().context("cannot start curl")?;
    let job = tie_to_us(&child);
    let (mut to, from) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
    std::thread::spawn(move || { let _ = to.write_all(request.as_bytes()); });
    // Read on its own thread, so that Stop also works while the model thinks.
    let (tx, lines) = std::sync::mpsc::channel();
    std::thread::spawn(move || for l in BufReader::new(from).lines().map_while(|l| l.ok()) { if tx.send(l).is_err() { break; } });
    Ok((Ends(child, job), lines))
}
```

[engine/src/cloud.rs, lines 208 to 222](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L208-L222)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
