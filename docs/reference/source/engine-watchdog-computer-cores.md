# cores in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn cores() -> usize
```

## Source

```
    fn cores() -> usize { std::thread::available_parallelism().map_or(1, |n| n.get()) }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 202 to 202](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L202-L202)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
