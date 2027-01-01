# cargo in engine/src/diag.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn cargo(exe: &Path, dir: &Path, prefix: &str) -> Result<Vec<Diagnostic>>
```

## Source

```
fn cargo(exe: &Path, dir: &Path, prefix: &str) -> Result<Vec<Diagnostic>> {
    let mut cmd = Command::new(exe);
    cmd.args(["check", "--workspace", "--all-targets", "--message-format=json", "--quiet"]);
    if let Some(bin) = exe.parent() { prepend_path(&mut cmd, bin); }
    let o = run(&mut cmd, dir, None, Duration::from_secs(600))?;
    if o.timed_out { anyhow::bail!("took longer than 10 minutes"); }
    let v: Vec<_> = o.stdout.lines().filter_map(|l| parse_rustc(l, prefix, dir)).collect();
    // For example a broken Cargo.toml, which has no JSON message.
    if v.is_empty() && !o.ok { anyhow::bail!("{}", o.stderr.lines().find(|l| l.starts_with("error")).unwrap_or("cargo check failed")); }
    Ok(v)
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)

[engine/src/diag.rs, lines 251 to 261](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L251-L261)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
