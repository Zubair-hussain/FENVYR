# failed in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn failed(status: &str, body: &str) -> Failed
```

## Source

```
fn failed(status: &str, body: &str) -> Failed {
    let e = refused(status, body);
    match status { "429" => Failed::Busy(e), "unreached" => Failed::Unreached(e), _ => Failed::Other(e) }
}
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)

[engine/src/cloud.rs, lines 199 to 202](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L199-L202)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
