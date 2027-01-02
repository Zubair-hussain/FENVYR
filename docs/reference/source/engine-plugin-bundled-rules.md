# bundled_rules in engine/src/plugin.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn bundled_rules() -> Vec<&'static str>
```

## Source

```
pub fn bundled_rules() -> Vec<&'static str> { BUNDLED.iter().map(|b| b.1).filter(|r| !r.is_empty()).collect() }
```

## Called from

- [engine/src/audit.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)

[engine/src/plugin.rs, lines 60 to 60](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs#L60-L60)

## See also

- [engine/src/plugin.rs](../source/engine-plugin.md)
