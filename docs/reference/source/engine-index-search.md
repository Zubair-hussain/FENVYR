# search in engine/src/index.rs

[Documentation](../README.md) · Source reference

Ranked search: the best line of each of the best-matching files.

## Signature

```
pub fn search(&self, root: &Path, query: &str, limit: usize) -> Vec<Hit>
```

## Source

```
    pub fn search(&self, root: &Path, query: &str, limit: usize) -> Vec<Hit> {
        let mut terms: Vec<String> = vec![];
        words(query.as_bytes(), true, |w| if !STOP.contains(&w) && !terms.iter().any(|t| t == w) { terms.push(w.to_string()) });
        let n = self.files.len() as f32;
        let mut scores: HashMap<u32, f32> = HashMap::new();
        for t in &terms {
            let Some(&id) = self.postings.by_name.get(t) else { continue };
            let list = self.posting(id);
            let idf = (1.0 + (n - list.len() as f32 + 0.5) / (list.len() as f32 + 0.5)).ln();
            for &(f, c) in list {
                let c = c as f32;
                let norm = 0.25 + 0.75 * self.postings.lens[f as usize] as f32 / self.postings.avg_len.max(1.0);
                *scores.entry(f).or_default() += idf * c * 2.2 / (c + 1.2 * norm);
            }
            // A file that defines the word matters more than one that mentions it.
            for &s in self.postings.symbols.get(t).into_iter().flatten().take(200) {
                *scores.entry(self.symbols[s as usize].file).or_default() += idf * 2.0;
            }
        }
        for (f, s) in scores.iter_mut() { if !self.files[*f as usize].lang.is_code() { *s *= 0.6; } }
        let mut top: Vec<_> = scores.into_iter().collect();
        top.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        top.truncate(limit);
        top.par_iter().filter_map(|&(f, score)| {
            let path = &self.files[f as usize].path;
            let text = read_text(&root.join(path)).ok()?;
            let (mut best, mut best_n) = ((1, ""), 0);
            for (i, l) in text.lines().enumerate() {
                let low = l.to_ascii_lowercase();
                let mut hits = terms.iter().filter(|t| low.contains(t.as_str())).count() * 2;
                if hits > 0 && self.defines(f, i as u32 + 1) { hits += 1; }
                if hits > best_n { best = (i + 1, l); best_n = hits; }
            }
            Some(Hit { file: path.clone(), line: best.0 as u32, text: clip(best.1), score })
        }).collect()
    }
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/index.rs, lines 324 to 359](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L324-L359)

## See also

- [engine/src/index.rs](../source/engine-index.md)
