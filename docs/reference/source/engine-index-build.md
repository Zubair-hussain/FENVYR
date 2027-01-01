# build in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn build(d: &Path) -> (Index, Stats)
```

## Source

```
    fn build(d: &Path) -> (Index, Stats) { Index::refresh(d, None, &|_, _| {}).unwrap() }
```

## Called from

- [engine/src/docs.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/plugin.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs)

[engine/src/index.rs, lines 438 to 438](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L438-L438)

## See also

- [engine/src/index.rs](../source/engine-index.md)
