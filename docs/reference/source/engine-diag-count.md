# count in engine/src/diag.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn count(n: usize, kind: &str) -> String
```

## Source

```
fn count(n: usize, kind: &str) -> String { format!("{n} {kind}file{}", if n == 1 { "" } else { "s" }) }
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/docs.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/lang.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs)
- [engine/src/main.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/main.rs)
- [engine/src/plugin.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [engine/src/skill.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs)
- [engine/src/watchdog/circuits/secrets.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/secrets.rs)

[engine/src/diag.rs, lines 227 to 227](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L227-L227)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
