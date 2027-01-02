# name_for in engine/src/create.rs

[Documentation](../README.md) · Source reference

A free file name made from the first words of the request.

## Signature

```
pub fn name_for(text: &str, ext: &str) -> Result<PathBuf>
```

## Source

```
pub fn name_for(text: &str, ext: &str) -> Result<PathBuf> {
    let slug: String = text.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let slug = slug.split('-').filter(|w| !w.is_empty()).take(6).collect::<Vec<_>>().join("-");
    let slug: String = if slug.is_empty() { "picture".into() } else { slug.chars().take(60).collect() };
    std::fs::create_dir_all(gallery())?;
    Ok((1..).map(|i| gallery().join(if i == 1 { format!("{slug}.{ext}") } else { format!("{slug}-{i}.{ext}") })).find(|p| !p.exists()).unwrap())
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/create.rs, lines 46 to 52](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L46-L52)

## See also

- [engine/src/create.rs](../source/engine-create.md)
