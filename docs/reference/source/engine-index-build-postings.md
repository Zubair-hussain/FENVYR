# build_postings in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn build_postings(&mut self)
```

## Source

```
    fn build_postings(&mut self) {
        let mut offsets = vec![0u32; self.terms.len() + 1];
        for f in &self.fwd { for (t, _) in decode(f) { if let Some(o) = offsets.get_mut(t as usize + 1) { *o += 1; } } }
        for i in 1..offsets.len() { offsets[i] += offsets[i - 1]; }
        let mut next = offsets.clone();
        let mut entries = vec![(0u32, 0u16); *offsets.last().unwrap_or(&0) as usize];
        let mut lens = Vec::with_capacity(self.fwd.len());
        for (i, f) in self.fwd.iter().enumerate() {
            let mut len = 0;
            for (t, c) in decode(f) {
                if (t as usize) < self.terms.len() { entries[next[t as usize] as usize] = (i as u32, c); next[t as usize] += 1; len += c as u32; }
            }
            lens.push(len);
        }
        let mut symbols: HashMap<String, Vec<u32>> = HashMap::new();
        for (i, s) in self.symbols.iter().enumerate() { symbols.entry(s.name.to_lowercase()).or_default().push(i as u32); }
        self.postings = Postings {
            avg_len: lens.iter().map(|&l| l as f64).sum::<f64>() as f32 / lens.len().max(1) as f32,
            by_name: self.terms.iter().enumerate().map(|(i, t)| (t.clone(), i as u32)).collect(),
            offsets, entries, lens, symbols,
        };
    }
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/index.rs, lines 284 to 305](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L284-L305)

## See also

- [engine/src/index.rs](../source/engine-index.md)
