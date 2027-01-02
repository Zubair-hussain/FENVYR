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

- [engine/src/audit.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)
- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/plugin.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [engine/src/watchdog/circuits/network.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/network.rs)
- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)
- [engine/src/watchdog/limits.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs)

[engine/src/audit.rs, lines 50 to 50](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs#L50-L50)

## See also

- [engine/src/audit.rs](../source/engine-audit.md)
