# nvidia in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn nvidia(text: &str) -> (Option<u32>, Option<u32>)
```

## Source

```
fn nvidia(text: &str) -> (Option<u32>, Option<u32>) {
    let column = |i: usize| text.lines().filter_map(|l| l.split(',').nth(i)?.trim().parse().ok()).max();
    (column(0), column(1))
}
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 29 to 32](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L29-L32)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
