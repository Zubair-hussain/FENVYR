# edit_size in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn edit_size(p: &Path) -> Result<(u32, u32)>
```

## Source

```
pub fn edit_size(p: &Path) -> Result<(u32, u32)> { let (w, h) = dimensions(p)?; Ok(fit(w, h)) }
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/create.rs, lines 301 to 301](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L301-L301)

## See also

- [engine/src/create.rs](../source/engine-create.md)
