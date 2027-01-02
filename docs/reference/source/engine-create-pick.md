# pick in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn pick(list: &str) -> Option<String>
```

## Source

```
fn pick(list: &str) -> Option<String> {
    list.lines().filter_map(|l| l.trim().split_once('\t')).find(|(_, n)| ["NVIDIA", "GeForce", "Radeon RX", "Radeon Pro", "Arc(TM)"].iter().any(|k| n.contains(k))).map(|(d, _)| d.to_string())
}
```

[engine/src/create.rs, lines 213 to 215](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L213-L215)

## See also

- [engine/src/create.rs](../source/engine-create.md)
