# keep_to in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

macOS cannot tie a program to cores. It gets fewer threads, and breaks.

## Signature

```
fn keep_to(_: usize) -> bool
```

## Source

```
    fn keep_to(_: usize) -> bool { true }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 227 to 227](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L227-L227)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
