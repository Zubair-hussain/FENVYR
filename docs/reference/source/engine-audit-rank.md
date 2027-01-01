# rank in engine/src/audit.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn rank(sev: &str) -> u8
```

## Source

```
pub fn rank(sev: &str) -> u8 { match sev { "critical" => 0, "high" => 1, "medium" => 2, _ => 3 } }
```

[engine/src/audit.rs, lines 95 to 95](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs#L95-L95)

## See also

- [engine/src/audit.rs](../source/engine-audit.md)
