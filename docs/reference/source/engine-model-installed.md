# installed in engine/src/model.rs

[Documentation](../README.md) · Source reference

Installed models, smallest first.

## Signature

```
pub fn installed() -> Vec<ModelFile>
```

## Source

```
pub fn installed() -> Vec<ModelFile> {
    let mut v: Vec<ModelFile> = std::fs::read_dir(app_dir().join("models")).into_iter().flatten().flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "gguf"))
        .map(|e| ModelFile { name: e.path().file_stem().unwrap_or_default().to_string_lossy().into(), bytes: e.metadata().map_or(0, |m| m.len()), path: e.path() }).collect();
    v.sort_by_key(|m| m.bytes);
    v
}
```

## Called from

- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)

[engine/src/model.rs, lines 21 to 27](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L21-L27)

## See also

- [engine/src/model.rs](../source/engine-model.md)
