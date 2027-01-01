# stats in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn stats(&self, updated: usize, removed: usize) -> Stats
```

## Source

```
    pub fn stats(&self, updated: usize, removed: usize) -> Stats {
        let mut by: HashMap<&str, u64> = HashMap::new();
        for f in &self.files { *by.entry(f.lang.name()).or_default() += f.lines as u64; }
        let mut languages: Vec<_> = by.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        languages.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        Stats { files: self.files.len(), lines: self.files.iter().map(|f| f.lines as u64).sum(), bytes: self.files.iter().map(|f| f.size).sum(),
            symbols: self.symbols.len(), terms: self.terms.len(), skipped: self.skipped, updated, removed, languages }
    }
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/index.rs, lines 307 to 314](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L307-L314)

## See also

- [engine/src/index.rs](../source/engine-index.md)
