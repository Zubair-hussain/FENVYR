# go in engine/src/diag.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn go(exe: &Path, dir: &Path, root: &Path, prefix: &str) -> Result<Vec<Diagnostic>>
```

## Source

```
fn go(exe: &Path, dir: &Path, root: &Path, prefix: &str) -> Result<Vec<Diagnostic>> {
    let go = |args: &[&str]| { let mut c = Command::new(exe); c.args(args).env("GOTOOLCHAIN", "local"); run(&mut c, dir, None, Duration::from_secs(300)) };
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let b = go(&["build", "-gcflags=-e", "-o", null, "./..."])?;
    if b.timed_out { anyhow::bail!("took longer than 5 minutes"); }
    let mut v = parse_gnu(&b.stderr, "go", root, prefix);
    if v.is_empty() {
        // vet also type-checks tests, and finds mistakes that still compile.
        let o = go(&["vet", "./..."])?;
        v = parse_gnu(&o.stderr, "go vet", root, prefix);
        let compile = ["undefined:", "cannot use", "declared and not used", "imported and not used", "missing return", "expected "];
        for d in v.iter_mut() { if !compile.iter().any(|c| d.message.contains(c)) { d.severity = "warning".into(); } }
        if v.is_empty() && !b.ok { anyhow::bail!("{}", b.stderr.lines().find(|l| !l.starts_with('#')).unwrap_or("go build failed")); }
    }
    Ok(v)
}
```

[engine/src/diag.rs, lines 298 to 313](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L298-L313)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
