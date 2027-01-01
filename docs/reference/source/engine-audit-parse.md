# parse in engine/src/audit.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn parse(json: &str) -> Result<Vec<Rule>>
```

## Source

```
pub fn parse(json: &str) -> Result<Vec<Rule>> { serde_json::from_str(json).context("the rules file is not valid") }
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/plugin.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/audit.rs, lines 48 to 48](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs#L48-L48)

## See also

- [engine/src/audit.rs](../source/engine-audit.md)
