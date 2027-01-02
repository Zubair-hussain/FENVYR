# font in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn font() -> Option<PathBuf>
```

## Source

```
fn font() -> Option<PathBuf> {
    ["C:/Windows/Fonts/seguisb.ttf", "C:/Windows/Fonts/arialbd.ttf", "/System/Library/Fonts/Supplemental/Arial Bold.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans-Bold.ttf"].iter().map(PathBuf::from).find(|p| p.is_file())
}
```

[engine/src/create.rs, lines 219 to 221](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L219-L221)

## See also

- [engine/src/create.rs](../source/engine-create.md)
