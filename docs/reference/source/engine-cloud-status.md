# status in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

curl ends with the status and the time it took to get a safe connection. Without one, nothing was sent.

## Signature

```
fn status(last: &str) -> &str
```

## Source

```
fn status(last: &str) -> &str {
    match last.split_once(' ') { Some(("000", t)) if t.trim().parse() == Ok(0.0) => "unreached", Some((s, _)) => s, None => last }
}
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/proc.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)

[engine/src/cloud.rs, lines 195 to 197](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L195-L197)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
