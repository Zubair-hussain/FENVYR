# device in engine/src/model.rs

[Documentation](../README.md) · Source reference

Laptops often list a slow built-in graphics chip first. On the machine this was written on, the separate card was five times faster at writing text.

## Signature

```
fn device(exe: &std::path::Path) -> Option<String>
```

## Source

```
fn device(exe: &std::path::Path) -> Option<String> {
    if let Ok(d) = std::env::var("FENVYR_DEVICE") { return Some(d); }
    let o = run(Command::new(exe).arg("--list-devices"), std::path::Path::new("."), None, Duration::from_secs(20)).ok()?;
    pick_device(&format!("{}\n{}", o.stdout, o.stderr))
}
```

## Called from

- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)

[engine/src/model.rs, lines 150 to 154](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L150-L154)

## See also

- [engine/src/model.rs](../source/engine-model.md)
