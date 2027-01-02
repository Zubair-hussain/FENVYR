# memory_free in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn memory_free() -> Option<u32>
```

## Source

```
    pub fn memory_free() -> Option<u32> { percent_after(&ask(Path::new("/usr/bin/memory_pressure"), &["-Q"])?, "free percentage:") }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 293 to 293](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L293-L293)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
