# json_error in engine/src/diag.rs

[Documentation](../README.md) · Source reference

Files that may hold comments or a last comma, such as tsconfig.json, are left alone.

## Signature

```
fn json_error(path: &str, src: &[u8]) -> Option<Diagnostic>
```

## Source

```
fn json_error(path: &str, src: &[u8]) -> Option<Diagnostic> {
    let src = src.strip_prefix(b"\xef\xbb\xbf").unwrap_or(src);
    let name = path.rsplit('/').next().unwrap_or(path);
    let relaxed = ["tsconfig", "jsconfig", ".eslintrc", ".babelrc", "devcontainer"].iter().any(|n| name.starts_with(n)) || path.split('/').any(|d| d == ".vscode");
    if relaxed || src.trim_ascii().is_empty() { return None; }
    let ok = |b: &[u8]| serde_json::from_slice::<serde::de::IgnoredAny>(b);
    ok(src).err()?;
    // Reading it in full takes longer, but explains the mistake better.
    let e = serde_json::from_slice::<Value>(src).err()?;
    // A "/" outside a string means comments, and one value on each line is a common format for logs.
    let (mut inside, mut escaped) = (false, false);
    for &b in src {
        if escaped { escaped = false; } else if inside && b == b'\\' { escaped = true; } else if b == b'"' { inside = !inside; } else if b == b'/' && !inside { return None; }
    }
    let message = e.to_string();
    if message.starts_with("recursion") || src.split(|&b| b == b'\n').filter(|l| !l.trim_ascii().is_empty()).all(|l| ok(l).is_ok()) { return None; }
    let mut d = diag(path, e.line().max(1) as u32, e.column().max(1) as u32, "error", message.split(" at line ").next().unwrap_or(&message), "json");
    d.code = "syntax".into();
    Some(d)
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)

[engine/src/diag.rs, lines 206 to 225](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L206-L225)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
