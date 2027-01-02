# size in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn size(shape: &str) -> Result<(u32, u32)>
```

## Source

```
pub fn size(shape: &str) -> Result<(u32, u32)> {
    Ok(match shape { "" | "wide" => (1280, 720), "tall" => (720, 1280), "square" => (1024, 1024), s => bail!("the shape {s} is not known. Choose wide, tall or square") })
}
```

[engine/src/create.rs, lines 60 to 62](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L60-L62)

## See also

- [engine/src/create.rs](../source/engine-create.md)
