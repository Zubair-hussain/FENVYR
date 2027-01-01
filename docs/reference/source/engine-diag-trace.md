# trace in engine/src/diag.rs

[Documentation](../README.md) · Source reference

Pulls every file:line out of a pasted error, panic or stack trace and matches it to a file in the project.

## Signature

```
pub fn trace(root: &Path, ix: &Index, text: &str) -> Vec<Frame>
```

## Source

```
pub fn trace(root: &Path, ix: &Index, text: &str) -> Vec<Frame> {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r#"File "([^"]+)", line (\d+)|((?:[A-Za-z]:)?[\w@%+~ ./\\-]*[\w-]+\.(?:rs|go|tsx?|jsx?|mjs|cjs|mts|py|cpp|cc|cxx|c|hpp|h|java|cs|kt|swift|php|rb))(?::(\d+)|\((\d+)|:line (\d+)| on line (\d+))"#).unwrap());
    let mut out: Vec<Frame> = vec![];
    for c in RE.captures_iter(text) {
        let raw = c.get(1).or(c.get(3)).map_or("", |m| m.as_str()).trim().replace('\\', "/");
        let raw = raw.rsplit("at ").next().unwrap_or(&raw).trim_start_matches("./");
        let Some(line) = [2, 4, 5, 6, 7].iter().find_map(|&i| c.get(i)).and_then(|m| m.as_str().parse().ok()) else { continue };
        // Longest matching path ending wins, so src/a.rs beats other/a.rs.
        let best = ix.files.iter().filter(|f| raw == f.path || raw.ends_with(&format!("/{}", f.path)) || f.path.ends_with(&format!("/{raw}")))
            .max_by_key(|f| (raw == f.path, f.path.len()));
        let (file, in_project) = best.map_or((raw.to_string(), false), |f| (f.path.clone(), true));
        let text = if in_project { read_text(&root.join(&file)).ok().and_then(|t| t.lines().nth((line as usize).saturating_sub(1)).map(clip)).unwrap_or_default() } else { String::new() };
        let f = Frame { file, line, in_project, text };
        if !out.contains(&f) { out.push(f); }
    }
    out
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/diag.rs, lines 367 to 384](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L367-L384)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
