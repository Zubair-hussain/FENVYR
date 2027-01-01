# relative in engine/src/diag.rs

[Documentation](../README.md) · Source reference

Project-relative path, or None for files outside the project.

## Signature

```
fn relative(p: &str, root: &Path, prefix: &str) -> Option<String>
```

## Source

```
fn relative(p: &str, root: &Path, prefix: &str) -> Option<String> {
    let p = p.trim().replace('\\', "/");
    if Path::new(&p).is_absolute() || p.starts_with('/') {
        let strip = |s: String| s.trim_start_matches("//?/").to_string();
        let r = strip(root.to_string_lossy().replace('\\', "/"));
        let (pl, rl) = if cfg!(windows) { (p.to_lowercase(), r.to_lowercase()) } else { (p.clone(), r.clone()) };
        return pl.strip_prefix(&rl).filter(|x| x.starts_with('/')).map(|x| p[p.len() - x.len() + 1..].to_string());
    }
    let mut parts: Vec<&str> = prefix.split('/').filter(|s| !s.is_empty()).collect();
    for s in p.split('/') { match s { "." | "" => {} ".." => { parts.pop()?; } s => parts.push(s) } }
    Some(parts.join("/"))
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)

[engine/src/diag.rs, lines 347 to 358](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L347-L358)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
