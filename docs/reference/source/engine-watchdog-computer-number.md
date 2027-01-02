# number in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn number(p: PathBuf) -> Option<u32>
```

## Source

```
    fn number(p: PathBuf) -> Option<u32> { std::fs::read_to_string(p).ok()?.trim().parse().ok() }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 264 to 264](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L264-L264)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
