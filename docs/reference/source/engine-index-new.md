# new in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn new(existing: Vec<String>) -> Self
```

## Source

```
    fn new(existing: Vec<String>) -> Self {
        let v = Vocab { shards: (0..64).map(|_| RwLock::default()).collect(), next: (existing.len() as u32).into() };
        for (i, t) in existing.into_iter().enumerate() {
            v.shards[shard(&t)].write().unwrap().insert(t.into(), i as u32);
        }
        v
    }
```

[engine/src/index.rs, lines 64 to 70](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L64-L70)

## See also

- [engine/src/index.rs](../source/engine-index.md)
