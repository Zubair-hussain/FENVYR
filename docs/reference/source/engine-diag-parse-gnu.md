# parse_gnu in engine/src/diag.rs

[Documentation](../README.md) · Source reference

`file:line:col: error: message`, used by gcc, clang, go and javac.

## Signature

```
fn parse_gnu(text: &str, source: &str, root: &Path, prefix: &str) -> Vec<Diagnostic>
```

## Source

```
fn parse_gnu(text: &str, source: &str, root: &Path, prefix: &str) -> Vec<Diagnostic> {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:vet: )?((?:[A-Za-z]:)?[^:\n]+):(\d+):(?:(\d+):)? (?:(fatal error|error|warning|note): )?(.*)$").unwrap());
    let mut out: Vec<Diagnostic> = vec![];
    for l in text.lines() {
        let Some(c) = RE.captures(l.trim_end()) else { continue };
        let Some(file) = relative(&c[1], root, prefix) else { continue };
        let sev = c.get(4).map_or("error", |m| m.as_str());
        if sev == "note" { if let Some(d) = out.last_mut() { d.help = c[5].into(); } continue; }
        let mut msg = c[5].to_string();
        let mut code = String::new();
        if let Some(i) = msg.rfind(" [-W") { code = msg[i + 2..].trim_end_matches(']').into(); msg.truncate(i); }
        let mut d = diag(&file, c[2].parse().unwrap_or(1), c.get(3).and_then(|m| m.as_str().parse().ok()).unwrap_or(1), if sev == "warning" { sev } else { "error" }, msg, source);
        d.code = code;
        out.push(d);
    }
    out
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)

[engine/src/diag.rs, lines 328 to 344](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L328-L344)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
