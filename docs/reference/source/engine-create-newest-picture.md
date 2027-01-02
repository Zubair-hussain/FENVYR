# newest_picture in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn newest_picture() -> Option<PathBuf>
```

## Source

```
pub fn newest_picture() -> Option<PathBuf> {
    std::fs::read_dir(gallery()).ok()?.flatten().map(|e| e.path()).filter(|p| is_picture(p)).max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/create.rs, lines 54 to 56](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L54-L56)

## See also

- [engine/src/create.rs](../source/engine-create.md)
