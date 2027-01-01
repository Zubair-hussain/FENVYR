# find in engine/src/index.rs

[Documentation](../README.md) · Source reference

Exact text or regex search. Text searches use the index to skip files that cannot match; every reported line is read from disk.

## Signature

```
pub fn find(&self, root: &Path, pattern: &str, is_regex: bool, limit: usize) -> Result<Vec<Hit>>
```

## Source

```
    pub fn find(&self, root: &Path, pattern: &str, is_regex: bool, limit: usize) -> Result<Vec<Hit>> {
        let re = Regex::new(&if is_regex { pattern.to_string() } else { regex::escape(pattern) }).context("that is not a valid regular expression")?;
        let files: Vec<u32> = match (!is_regex).then(|| self.candidates(pattern)).flatten() {
            Some(c) => c,
            None => (0..self.files.len() as u32).collect(),
        };
        let mut out = vec![];
        // In chunks, so a common word in a huge project stops early.
        for chunk in files.chunks(512) {
            let mut hits: Vec<Hit> = chunk.par_iter().flat_map_iter(|&f| {
                let path = &self.files[f as usize].path;
                let text = read_text(&root.join(path)).unwrap_or_default();
                if !re.is_match(&text) { return vec![]; }
                text.lines().enumerate().filter(|(_, l)| re.is_match(l)).take(limit)
                    .map(|(i, l)| Hit { file: path.clone(), line: i as u32 + 1, text: clip(l), score: 1.0 }).collect()
            }).collect();
            out.append(&mut hits);
            if out.len() >= limit { break; }
        }
        out.truncate(limit);
        Ok(out)
    }
```

[engine/src/index.rs, lines 368 to 389](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L368-L389)

## See also

- [engine/src/index.rs](../source/engine-index.md)
