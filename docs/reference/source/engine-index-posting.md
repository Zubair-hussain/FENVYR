# posting in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn posting(&self, id: u32) -> &[(u32, u16)]
```

## Source

```
    fn posting(&self, id: u32) -> &[(u32, u16)] {
        let p = &self.postings;
        &p.entries[p.offsets[id as usize] as usize..p.offsets[id as usize + 1] as usize]
    }
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/index.rs, lines 316 to 319](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L316-L319)

## See also

- [engine/src/index.rs](../source/engine-index.md)
