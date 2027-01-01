# sarif in engine/src/audit.rs

[Documentation](../README.md) · Source reference

SARIF, the format GitHub code scanning reads.

## Signature

```
pub fn sarif(a: &Audit, rules: &[Rule]) -> serde_json::Value
```

## Source

```
pub fn sarif(a: &Audit, rules: &[Rule]) -> serde_json::Value {
    let level = |s: &str| match s { "critical" | "high" => "error", "medium" => "warning", _ => "note" };
    json!({ "version": "2.1.0", "$schema": "https://json.schemastore.org/sarif-2.1.0.json", "runs": [{
        "tool": { "driver": { "name": "Fenvyr sightaud", "version": env!("CARGO_PKG_VERSION"),
            "rules": rules.iter().map(|r| json!({ "id": r.id, "shortDescription": { "text": r.title }, "help": { "text": r.fix }, "properties": { "tags": [format!("external/cwe/cwe-{:03}", r.cwe)] } })).collect::<Vec<_>>() } },
        "results": a.findings.iter().map(|f| json!({ "ruleId": f.rule, "level": level(&f.severity), "message": { "text": format!("{}. {}", f.title, f.fix) },
            "locations": [{ "physicalLocation": { "artifactLocation": { "uri": f.file }, "region": { "startLine": f.line } } }] })).collect::<Vec<_>>() }] })
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/audit.rs, lines 111 to 118](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs#L111-L118)

## See also

- [engine/src/audit.rs](../source/engine-audit.md)
