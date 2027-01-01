# candidates in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn candidates(&self, literal: &str) -> Option<Vec<u32>>
```

## Source

```
    fn candidates(&self, literal: &str) -> Option<Vec<u32>> {
        let mut result: Option<Vec<bool>> = None;
        let mut ws = vec![];
        if words(literal.as_bytes(), false, |w| ws.push(w.to_string())) { return None; }
        for w in ws {
            let mut mark: Vec<bool> = self.files.iter().map(|f| f.long_words).collect();
            let ids: Vec<u32> = self.terms.par_iter().enumerate().filter(|(_, t)| t.contains(&w)).map(|(i, _)| i as u32).collect();
            for id in ids { for &(f, _) in self.posting(id) { mark[f as usize] = true; } }
            result = Some(match result { None => mark, Some(r) => r.iter().zip(&mark).map(|(a, b)| *a && *b).collect() });
        }
        Some(result?.iter().enumerate().filter(|(_, &m)| m).map(|(i, _)| i as u32).collect())
    }
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/index.rs, lines 391 to 402](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L391-L402)

## See also

- [engine/src/index.rs](../source/engine-index.md)
