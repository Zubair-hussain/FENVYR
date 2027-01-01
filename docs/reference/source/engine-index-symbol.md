# symbol in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn symbol(&self, name: &str, limit: usize) -> Vec<(&Symbol, &str)>
```

## Source

```
    pub fn symbol(&self, name: &str, limit: usize) -> Vec<(&Symbol, &str)> {
        let ids = self.postings.symbols.get(&name.to_lowercase()).cloned().unwrap_or_default();
        let mut v: Vec<_> = ids.iter().map(|&i| &self.symbols[i as usize]).collect();
        v.sort_by_key(|s| s.name != name);
        v.into_iter().take(limit).map(|s| (s, self.files[s.file as usize].path.as_str())).collect()
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/index.rs, lines 404 to 409](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L404-L409)

## See also

- [engine/src/index.rs](../source/engine-index.md)
