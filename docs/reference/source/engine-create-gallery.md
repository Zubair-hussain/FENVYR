# gallery in engine/src/create.rs

[Documentation](../README.md) · Source reference

Where everything made here is kept: ~/Fenvyr.

## Signature

```
pub fn gallery() -> PathBuf
```

## Source

```
pub fn gallery() -> PathBuf { std::env::var_os("FENVYR_GALLERY").map(PathBuf::from).or_else(|| home().map(|h| h.join("Fenvyr"))).unwrap_or_else(|| "Fenvyr".into()) }
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/webapp/store.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[engine/src/create.rs, lines 42 to 42](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L42-L42)

## See also

- [engine/src/create.rs](../source/engine-create.md)
