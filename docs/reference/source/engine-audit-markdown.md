# markdown in engine/src/audit.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn markdown(a: &Audit) -> String
```

## Source

````
pub fn markdown(a: &Audit) -> String {
    let c = |s: &str| a.counts.get(s).copied().unwrap_or(0);
    let mut s = format!("# Fenvyr audit\n\n{} files and {} lines checked with {} rules.\n\n| Critical | High | Medium | Low |\n|---|---|---|---|\n| {} | {} | {} | {} |\n\n", a.files, a.lines, a.rules, c("critical"), c("high"), c("medium"), c("low"));
    for f in &a.findings {
        s += &format!("### {}: {} (`{}`{})\n\n`{}:{}`\n\n```text\n{}\n```\n\n**Fix:** {}\n\n", f.severity.to_uppercase(), f.title, f.rule, if f.cwe == 0 { String::new() } else { format!(", CWE-{}", f.cwe) }, f.file, f.line, f.text.replace("```", "'''"), f.fix);
    }
    s + "These are pattern checks. They show where to look; a clean result does not prove the project is safe.\n"
}
````

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/audit.rs, lines 145 to 152](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs#L145-L152)

## See also

- [engine/src/audit.rs](../source/engine-audit.md)
