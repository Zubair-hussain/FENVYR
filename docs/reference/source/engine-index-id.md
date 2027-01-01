# id in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn id(&self, t: &str) -> u32
```

## Source

```
    fn id(&self, t: &str) -> u32 {
        let s = &self.shards[shard(t)];
        if let Some(&id) = s.read().unwrap().get(t) { return id; }
        *s.write().unwrap().entry(t.into()).or_insert_with(|| self.next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }
```

[engine/src/index.rs, lines 71 to 75](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L71-L75)

## See also

- [engine/src/index.rs](../source/engine-index.md)
