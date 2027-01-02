# inside in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn inside(dir: &str) -> impl Iterator<Item = PathBuf>
```

## Source

```
    fn inside(dir: &str) -> impl Iterator<Item = PathBuf> { std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 266 to 266](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L266-L266)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
