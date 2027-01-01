# refresh in engine/src/index.rs

[Documentation](../README.md) · Source reference

Brings the index up to date. Only new and changed files are read.

## Signature

```
pub fn refresh(root: &Path, old: Option<Index>, progress: &(dyn Fn(usize, usize) + Sync)) -> Result<(Index, Stats)>
```

## Source

```
    pub fn refresh(root: &Path, old: Option<Index>, progress: &(dyn Fn(usize, usize) + Sync)) -> Result<(Index, Stats)> {
        let mut old = old.or_else(|| Index::load(root)).unwrap_or_default();
        let (found, skipped) = walk(root);
        let old_pos: HashMap<String, usize> = old.files.iter().enumerate().map(|(i, f)| (f.path.clone(), i)).collect();
        let mut old_syms: HashMap<u32, Vec<Symbol>> = HashMap::new();
        for s in std::mem::take(&mut old.symbols) { old_syms.entry(s.file).or_default().push(s); }
        let kept = found.iter().filter(|f| old_pos.contains_key(&f.path)).count();
        let removed = old.files.len() - kept;
        let vocab = Vocab::new(std::mem::take(&mut old.terms));
        let done = std::sync::atomic::AtomicUsize::new(0);
        let total = found.len();

        type Built = (FileRec, Vec<u8>, Vec<Symbol>, bool);
        let built: Vec<Option<Built>> = found.into_par_iter().map(|f| {
            let d = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if d % 2048 == 0 { progress(d, total); }
            if let Some(&i) = old_pos.get(&f.path) {
                let o = &old.files[i];
                if o.size == f.size && o.mtime == f.mtime {
                    return Some((o.clone(), old.fwd[i].clone(), old_syms.get(&(i as u32)).cloned().unwrap_or_default(), false));
                }
            }
            let src = std::fs::read(root.join(&f.path)).ok()?;
            if src[..src.len().min(8192)].contains(&0) { return None; }
            let mut counts: HashMap<u32, u16> = HashMap::new();
            let long_words = words(&src, true, |w| { let c = counts.entry(vocab.id(w)).or_default(); *c = c.saturating_add(1); });
            let mut list: Vec<_> = counts.into_iter().collect();
            list.sort_unstable();
            let (mut enc, mut prev) = (Vec::with_capacity(list.len() * 3), 0);
            for (id, c) in list { put(&mut enc, id - prev); put(&mut enc, c as u32); prev = id; }
            let syms = symbols_of(&src, f.lang).into_iter().map(|(name, kind, line)| Symbol { name, kind: kind.into(), file: 0, line }).collect();
            let lines = src.iter().filter(|&&b| b == b'\n').count() as u32 + (src.last().is_some_and(|&b| b != b'\n')) as u32;
            Some((FileRec { path: f.path, lang: f.lang, size: f.size, mtime: f.mtime, lines, long_words }, enc, syms, true))
        }).collect();

        let mut ix = Index { version: VERSION, skipped, ..Default::default() };
        let mut updated = 0;
        for (rec, enc, syms, fresh) in built.into_iter().flatten() {
            let id = ix.files.len() as u32;
            updated += fresh as usize;
            ix.files.push(rec);
            ix.fwd.push(enc);
            ix.symbols.extend(syms.into_iter().map(|s| Symbol { file: id, ..s }));
        }
        ix.terms = vocab.into_terms();
        ix.build_postings();
        if updated > 0 || removed > 0 || !index_path(root).exists() { ix.save(root)?; }
        let stats = ix.stats(updated, removed);
        Ok((ix, stats))
    }
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/index.rs, lines 225 to 274](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L225-L274)

## See also

- [engine/src/index.rs](../source/engine-index.md)
