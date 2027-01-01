# into_terms in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn into_terms(self) -> Vec<String>
```

## Source

```
    fn into_terms(self) -> Vec<String> {
        let mut out = vec![String::new(); self.next.into_inner() as usize];
        for s in self.shards { for (t, id) in s.into_inner().unwrap() { out[id as usize] = t.into(); } }
        out
    }
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/index.rs, lines 76 to 80](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L76-L80)

## See also

- [engine/src/index.rs](../source/engine-index.md)
