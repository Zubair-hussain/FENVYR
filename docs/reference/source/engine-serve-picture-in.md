# picture_in in engine/src/serve.rs

[Documentation](../README.md) · Source reference

`/edit fox.png make it snow`, or `/edit make it snow` for the newest picture.

## Signature

```
fn picture_in(&self, text: &str) -> Result<(PathBuf, String)>
```

## Source

```
    fn picture_in(&self, text: &str) -> Result<(PathBuf, String)> {
        let quoted = text.strip_prefix('"').and_then(|t| t.split_once('"'));
        if let Some((name, wish)) = quoted.or_else(|| text.split_once(' ')) {
            if create::is_picture(Path::new(name)) {
                let p = [self.root.join(name), create::gallery().join(name)].into_iter().find(|p| p.is_file()).with_context(|| format!("there is no picture called {name} here or in {}", create::gallery().display()))?;
                if wish.trim().is_empty() { bail!("say what to change in {name}"); }
                return Ok((p, wish.trim().into()));
            }
        }
        Ok((create::newest_picture().context("there is no picture to edit yet. Make one with /image, or name a file: /edit photo.jpg make it snow")?, text.into()))
    }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 266 to 276](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L266-L276)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
