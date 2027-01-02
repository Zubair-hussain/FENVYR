# audit in engine/src/audit.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn audit(rules: &[Rule], root: &Path, ix: &Index, under: Option<&str>, include_tests: bool) -> Result<Audit>
```

## Source

```
pub fn audit(rules: &[Rule], root: &Path, ix: &Index, under: Option<&str>, include_tests: bool) -> Result<Audit> {
    let compiled = compile(rules)?;
    let under = under.map(|u| u.replace('\\', "/")).map(|u| u.trim_start_matches("./").trim_end_matches('/').to_string()).filter(|u| !u.is_empty() && u != ".");
    let files: Vec<_> = ix.files.iter().filter(|f| under.as_ref().is_none_or(|u| f.path == *u || f.path.starts_with(&format!("{u}/")))).collect();
    let parts: Vec<_> = files.par_iter().filter_map(|f| Some(scan(&compiled, &read_text(&root.join(&f.path)).ok()?, f.lang, &f.path))).collect();
    let suppressed = parts.iter().map(|p| p.1).sum();
    let mut findings: Vec<Finding> = parts.into_iter().flat_map(|p| p.0).filter(|f| include_tests || !f.in_test).collect();
    findings.sort_by(|a, b| (rank(&a.severity), &a.file, a.line, &a.rule).cmp(&(rank(&b.severity), &b.file, b.line, &b.rule)));
    let mut counts: BTreeMap<String, usize> = ["critical", "high", "medium", "low"].iter().map(|s| (s.to_string(), 0)).collect();
    for f in &findings { *counts.entry(f.severity.clone()).or_default() += 1; }
    Ok(Audit { findings, counts, files: files.len(), lines: files.iter().map(|f| f.lines as u64).sum(), rules: rules.len(), suppressed })
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/audit.rs, lines 122 to 133](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs#L122-L133)

## See also

- [engine/src/audit.rs](../source/engine-audit.md)
