# pick_device in engine/src/model.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn pick_device(list: &str) -> Option<String>
```

## Source

```
fn pick_device(list: &str) -> Option<String> {
    list.lines().filter_map(|l| l.trim().split_once(": "))
        .find(|(id, name)| !id.contains(' ') && ["NVIDIA", "GeForce", "Radeon RX", "Radeon Pro", "Arc(TM)"].iter().any(|k| name.contains(k)))
        .map(|(id, _)| id.to_string())
}
```

## Called from

- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)

[engine/src/model.rs, lines 156 to 160](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L156-L160)

## See also

- [engine/src/model.rs](../source/engine-model.md)
