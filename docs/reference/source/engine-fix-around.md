# around in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn around(text: &str, line: u32, n: usize) -> Window
```

## Source

```
    fn around(text: &str, line: u32, n: usize) -> Window {
        let total = text.split('\n').count();
        let l = (line as usize).clamp(1, total) - 1;
        Window { start: l.saturating_sub(n), end: (l + n + 1).min(total) }
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 317 to 321](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L317-L321)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
