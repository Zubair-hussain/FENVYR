# percent_after in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

The number that follows `key`.

## Signature

```
fn percent_after(text: &str, key: &str) -> Option<u32>
```

## Source

```
fn percent_after(text: &str, key: &str) -> Option<u32> {
    text.split_once(key)?.1.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok()
}
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 304 to 306](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L304-L306)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
