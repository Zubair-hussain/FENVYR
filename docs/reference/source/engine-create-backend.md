# backend in engine/src/create.rs

[Documentation](../README.md) · Source reference

The separate graphics card, when there is one.

## Signature

```
fn backend(exe: &Path) -> Option<String>
```

## Source

```
fn backend(exe: &Path) -> Option<String> {
    if let Ok(d) = std::env::var("FENVYR_IMAGE_DEVICE") { return Some(d); }
    let o = crate::proc::run(Command::new(exe).arg("--list-devices"), Path::new("."), None, Duration::from_secs(20)).ok()?;
    pick(&o.stdout)
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)

[engine/src/create.rs, lines 208 to 212](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L208-L212)

## See also

- [engine/src/create.rs](../source/engine-create.md)
