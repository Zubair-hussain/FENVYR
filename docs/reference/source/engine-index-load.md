# load in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn load(root: &Path) -> Option<Index>
```

## Source

```
    pub fn load(root: &Path) -> Option<Index> {
        let bytes = std::fs::read(index_path(root)).ok()?;
        let mut ix: Index = postcard::from_bytes(&bytes).ok()?;
        if ix.version != VERSION || ix.fwd.len() != ix.files.len() { return None; }
        ix.build_postings();
        Some(ix)
    }
```

[engine/src/index.rs, lines 216 to 222](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L216-L222)

## See also

- [engine/src/index.rs](../source/engine-index.md)
