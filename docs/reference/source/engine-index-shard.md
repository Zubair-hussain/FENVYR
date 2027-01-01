# shard in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn shard(t: &str) -> usize
```

## Source

```
fn shard(t: &str) -> usize {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    t.hash(&mut h);
    h.finish() as usize % 64
}
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/index.rs, lines 82 to 86](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L82-L86)

## See also

- [engine/src/index.rs](../source/engine-index.md)
