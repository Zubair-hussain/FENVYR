# compile in engine/src/audit.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn compile(rules: &[Rule]) -> Result<Vec<Compiled>>
```

## Source

```
pub fn compile(rules: &[Rule]) -> Result<Vec<Compiled>> {
    rules.par_iter().map(|r| {
        if !matches!(r.severity.as_str(), "critical" | "high" | "medium" | "low") { bail!("rule {}: severity must be critical, high, medium or low", r.id); }
        if !matches!(r.on.as_str(), "code" | "text" | "tag" | "missing") { bail!("rule {}: match must be code, text, tag or missing", r.id); }
        Ok(Compiled {
            re: Regex::new(&format!("(?m){}", r.pattern)).with_context(|| format!("rule {}: the pattern is not valid", r.id))?,
            unless: if r.unless.is_empty() { None } else { Some(Regex::new(&r.unless).with_context(|| format!("rule {}: \"unless\" is not valid", r.id))?) },
            rule: r.clone(),
        })
    }).collect()
}
```

## Called from

- [engine/src/audit.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)
- [engine/src/plugin.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs)

[engine/src/audit.rs, lines 52 to 62](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs#L52-L62)

## See also

- [engine/src/audit.rs](../source/engine-audit.md)
