# mac_battery in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn mac_battery(text: &str) -> (bool, Option<u32>)
```

## Source

```
fn mac_battery(text: &str) -> (bool, Option<u32>) {
    let left = text.split_once('%').and_then(|(a, _)| a.rsplit(|c: char| !c.is_ascii_digit()).next()?.parse().ok());
    (text.contains("'Battery Power'"), left)
}
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 309 to 312](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L309-L312)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
