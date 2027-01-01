# walk in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn walk(root: &Path) -> (Vec<Found>, u32)
```

## Source

```
fn walk(root: &Path) -> (Vec<Found>, u32) {
    let (tx, rx) = std::sync::mpsc::channel();
    let skipped = std::sync::atomic::AtomicU32::new(0);
    ignore::WalkBuilder::new(root)
        .require_git(false)
        .filter_entry(|e| !(e.depth() > 0 && e.file_type().is_some_and(|t| t.is_dir()) && e.file_name().to_str().is_some_and(|n| SKIP_DIRS.contains(&n))))
        .threads(rayon::current_num_threads())
        .build_parallel()
        .run(|| {
            let (tx, skipped) = (tx.clone(), &skipped);
            Box::new(move |e| {
                let Ok(e) = e else { return ignore::WalkState::Continue };
                if !e.file_type().is_some_and(|t| t.is_file()) { return ignore::WalkState::Continue; }
                let rel = e.path().strip_prefix(root).unwrap_or(e.path()).to_string_lossy().replace('\\', "/");
                if let (Some(lang), Ok(md)) = (Lang::from_path(&rel), e.metadata()) {
                    if md.len() > MAX_FILE { skipped.fetch_add(1, std::sync::atomic::Ordering::Relaxed); return ignore::WalkState::Continue; }
                    let mtime = md.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as u64);
                    let _ = tx.send(Found { path: rel, lang, size: md.len(), mtime });
                }
                ignore::WalkState::Continue
            })
        });
    drop(tx);
    let mut v: Vec<_> = rx.into_iter().collect();
    v.sort_by(|a, b| a.path.cmp(&b.path));
    (v, skipped.into_inner())
}
```

[engine/src/index.rs, lines 187 to 213](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L187-L213)

## See also

- [engine/src/index.rs](../source/engine-index.md)
