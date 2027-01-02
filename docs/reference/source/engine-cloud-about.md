# about in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

How long the key works, and how much of this month is used.

## Signature

```
fn about(&self) -> Result<Value>
```

## Source

```
    fn about(&self) -> Result<Value> {
        let body = self.reach(|way| {
            let (_end, lines) = curl(self.request("/v1/account", None, 20) + way)?;
            let all: Vec<String> = lines.iter().collect();
            let (status, body) = all.split_last().map(|(s, b)| (status(s), b.join("\n"))).unwrap_or_default();
            if status == "200" { Ok(body) } else { Err(failed(status, &body)) }
        }).map_err(anyhow::Error::from)?;
        serde_json::from_str(&body).context("the cloud service gave an answer that cannot be read")
    }
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)

[engine/src/cloud.rs, lines 94 to 102](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L94-L102)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
