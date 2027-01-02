# many in engine/src/main.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn many(n: &Value, word: &str) -> String
```

## Source

```
fn many(n: &Value, word: &str) -> String { format!("{n} {word}{}", if n == 1 { "" } else { "s" }) }
```

[engine/src/main.rs, lines 63 to 63](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/main.rs#L63-L63)

## See also

- [engine/src/main.rs](../source/engine-main.md)
