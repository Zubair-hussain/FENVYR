# is_error in engine/src/diag.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn is_error(&self) -> bool
```

## Source

```
    pub fn is_error(&self) -> bool { self.severity == "error" }
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/diag.rs, lines 40 to 40](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L40-L40)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
