# syntax in engine/src/diag.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn syntax(root: &Path, files: &[&str], tool: &str, args: &[&str], progress: &dyn Fn(&str), r: &mut Report)
```

## Source

```
fn syntax(root: &Path, files: &[&str], tool: &str, args: &[&str], progress: &dyn Fn(&str), r: &mut Report) {
    let Some(exe) = which(tool).or_else(|| (tool == "python").then(|| which("python3")).flatten()) else {
        r.skipped.push(format!("{tool} syntax check: {tool} is not installed"));
        return;
    };
    progress(&format!("checking {} with {tool}", count(files.len(), "")));
    let chunk = files.len().div_ceil(rayon::current_num_threads().min(4)).max(50);
    let outs: Vec<_> = files.par_chunks(chunk).map(|c| run(Command::new(&exe).args(args), root, Some(&c.join("\n")), Duration::from_secs(120))).collect();
    for o in outs {
        match o {
            Ok(o) if o.ok => r.diagnostics.extend(o.stdout.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).map(|v| {
                let mut d = diag(v["file"].as_str().unwrap_or(""), v["line"].as_u64().unwrap_or(1) as u32, v["col"].as_u64().unwrap_or(1) as u32, "error", v["message"].as_str().unwrap_or("syntax error"), tool);
                d.code = "syntax".into();
                d
            })),
            Ok(o) => { r.skipped.push(format!("{tool} syntax check failed: {}", if o.timed_out { "took too long" } else { o.stderr.lines().last().unwrap_or("unknown reason") })); return; }
            Err(e) => { r.skipped.push(format!("{tool} syntax check failed: {e:#}")); return; }
        }
    }
    r.ran.push(format!("{tool} syntax check on {}", count(files.len(), "")));
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)

[engine/src/diag.rs, lines 229 to 249](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L229-L249)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
