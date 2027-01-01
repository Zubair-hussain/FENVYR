# tsc_check in engine/src/diag.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn tsc_check(node: &Path, tsc: &Path, dir: &Path, root: &Path, prefix: &str) -> Result<Vec<Diagnostic>>
```

## Source

```
fn tsc_check(node: &Path, tsc: &Path, dir: &Path, root: &Path, prefix: &str) -> Result<Vec<Diagnostic>> {
    let o = run(Command::new(node).arg(tsc).args(["--noEmit", "--pretty", "false"]), dir, None, Duration::from_secs(300))?;
    if o.timed_out { anyhow::bail!("took longer than 5 minutes"); }
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(.+?)\((\d+),(\d+)\): (error|warning) (TS\d+): (.*)$").unwrap());
    Ok(o.stdout.lines().filter_map(|l| {
        let c = RE.captures(l)?;
        let mut d = diag(&relative(&c[1], root, prefix)?, c[2].parse().ok()?, c[3].parse().ok()?, &c[4], &c[6], "tsc");
        d.code = c[5].into();
        Some(d)
    }).collect())
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)

[engine/src/diag.rs, lines 315 to 325](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L315-L325)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
