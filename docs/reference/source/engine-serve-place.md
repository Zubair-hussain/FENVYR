# place in engine/src/serve.rs

[Documentation](../README.md) · Source reference

`file.rs:12`, checked to be a real file inside the project.

## Signature

```
fn place(&self, s: &str) -> Option<(String, u32)>
```

## Source

```
    fn place(&self, s: &str) -> Option<(String, u32)> {
        let (f, l) = split_place(s)?;
        let ix = self.ix.as_ref()?;
        ix.files.iter().find(|r| r.path == f).map(|r| (r.path.clone(), l))
    }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/tui/render.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go)
- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)

[engine/src/serve.rs, lines 63 to 67](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L63-L67)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
