# index_path in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn index_path(root: &Path) -> PathBuf
```

## Source

```
pub fn index_path(root: &Path) -> PathBuf { root.join(".fenvyr").join("index.bin") }
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/index.rs, lines 174 to 174](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L174-L174)

## See also

- [engine/src/index.rs](../source/engine-index.md)
