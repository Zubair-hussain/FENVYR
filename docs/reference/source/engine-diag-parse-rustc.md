# parse_rustc in engine/src/diag.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn parse_rustc(line: &str, prefix: &str, dir: &Path) -> Option<Diagnostic>
```

## Source

```
fn parse_rustc(line: &str, prefix: &str, dir: &Path) -> Option<Diagnostic> {
    let v: Value = serde_json::from_str(line).ok()?;
    let m = &v["message"];
    let level = m["level"].as_str()?;
    if !matches!(level, "error" | "warning") { return None; }
    let span = m["spans"].as_array()?.iter().find(|s| s["is_primary"] == true)?;
    let name = span["file_name"].as_str()?.replace('\\', "/");
    if Path::new(&name).is_absolute() { return None; }
    let mut d = diag(&format!("{prefix}{name}"), span["line_start"].as_u64()? as u32, span["column_start"].as_u64()? as u32, level, m["message"].as_str()?, "cargo");
    d.code = m["code"]["code"].as_str().unwrap_or("").into();
    if let Some(l) = span["label"].as_str() { d.help = l.into(); }
    for c in m["children"].as_array()? {
        let text = c["message"].as_str().unwrap_or("");
        if matches!(c["level"].as_str(), Some("help" | "note")) && !text.starts_with('`') && d.help.len() < 400 {
            if !d.help.is_empty() { d.help.push_str("; "); }
            d.help.push_str(text);
        }
        if !d.edits.is_empty() { continue; }
        for s in c["spans"].as_array().into_iter().flatten() {
            if s["suggestion_applicability"] == "MachineApplicable" {
                let f = s["file_name"].as_str()?.replace('\\', "/");
                if Path::new(&f).is_absolute() || !dir.join(&f).is_file() { d.edits.clear(); break; }
                d.edits.push(Edit { file: format!("{prefix}{f}"), start: s["byte_start"].as_u64()? as usize, end: s["byte_end"].as_u64()? as usize, text: s["suggested_replacement"].as_str()?.into() });
            }
        }
    }
    Some(d)
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)

[engine/src/diag.rs, lines 269 to 296](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L269-L296)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
