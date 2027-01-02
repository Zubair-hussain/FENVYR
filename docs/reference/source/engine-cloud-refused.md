# refused in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn refused(status: &str, body: &str) -> anyhow::Error
```

## Source

```
fn refused(status: &str, body: &str) -> anyhow::Error {
    let said = serde_json::from_str::<Value>(body).ok().and_then(|v| v["error"].as_str().map(|s| s.chars().take(300).collect::<String>()));
    match (status, said) {
        (_, Some(s)) => anyhow!("{s}"),
        ("404", _) => anyhow!("the cloud service does not know this key"),
        ("" | "000" | "unreached", _) => anyhow!("the cloud could not be reached. Check your internet connection. Models on this computer work without it"),
        (s, _) => anyhow!("the cloud service did not answer properly ({s})"),
    }
}
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)
- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)
- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)
- [ui/internal/connect/slack.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go)

[engine/src/cloud.rs, lines 224 to 232](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L224-L232)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
