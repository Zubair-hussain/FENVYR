# reply in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn reply(status: &str, body: &str) -> String
```

## Source

```
    fn reply(status: &str, body: &str) -> String { format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()) }
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)

[engine/src/cloud.rs, lines 294 to 294](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L294-L294)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
