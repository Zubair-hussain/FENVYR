# is_picture in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn is_picture(p: &Path) -> bool
```

## Source

```
pub fn is_picture(p: &Path) -> bool { p.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg")) }
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/create.rs, lines 58 to 58](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L58-L58)

## See also

- [engine/src/create.rs](../source/engine-create.md)
