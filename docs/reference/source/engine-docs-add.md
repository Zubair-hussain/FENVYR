# add in engine/src/docs.rs

[Documentation](../README.md) · Source reference

Copies Markdown and text files into the offline library.

## Signature

```
pub fn add(path: &Path) -> Result<usize>
```

## Source

```
pub fn add(path: &Path) -> Result<usize> {
    if !path.exists() { bail!("{} does not exist", path.display()); }
    let base = path.parent().unwrap_or(path);
    let mut n = 0;
    for e in ignore::WalkBuilder::new(path).build().flatten().filter(|e| e.file_type().is_some_and(|t| t.is_file())) {
        if !matches!(e.path().extension().and_then(|x| x.to_str()), Some("md" | "mdx" | "txt" | "rst")) { continue; }
        let to = docs_dir().join(e.path().strip_prefix(base)?);
        std::fs::create_dir_all(to.parent().unwrap())?;
        std::fs::copy(e.path(), to)?;
        n += 1;
    }
    if n == 0 { bail!("no .md, .txt or .rst files found in {}", path.display()); }
    Ok(n)
}
```

[engine/src/docs.rs, lines 90 to 103](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L90-L103)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
