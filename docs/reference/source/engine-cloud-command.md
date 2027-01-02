# command in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

`cloud`, `cloud connect ADDRESS KEY` and `cloud off`.

## Signature

```
pub fn command(text: &str) -> Result<Value>
```

## Source

```
pub fn command(text: &str) -> Result<Value> {
    let mut words = text.split_whitespace();
    match (words.next(), words.next(), words.next(), words.next()) {
        (None, ..) => {}
        (Some("connect"), Some(address), Some(key), None) => {
            let a = Account::new(address, key)?;
            // Only a key that works is kept.
            let now = a.about()?;
            a.save()?;
            return Ok(a.show(Ok(now)));
        }
        (Some("off"), None, ..) => { if file().exists() { std::fs::remove_file(file()).context("the key could not be removed")?; } }
        _ => bail!("use: cloud, cloud connect ADDRESS KEY or cloud off"),
    }
    Ok(match account() { Some(a) => a.show(a.about()), None => json!({ "connected": false, "models": [] }) })
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/cloud.rs, lines 51 to 66](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L51-L66)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
