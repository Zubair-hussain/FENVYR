# first in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn first(dir: &Path, wanted: impl Fn(&str) -> bool) -> Option<PathBuf>
```

## Source

```
fn first(dir: &Path, wanted: impl Fn(&str) -> bool) -> Option<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file() && wanted(&p.file_name().unwrap_or_default().to_string_lossy().to_lowercase())).collect();
    v.sort();
    v.pop()
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/tui/render.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/webapp/sign.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/sign.go)

[engine/src/create.rs, lines 23 to 27](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L23-L27)

## See also

- [engine/src/create.rs](../source/engine-create.md)
