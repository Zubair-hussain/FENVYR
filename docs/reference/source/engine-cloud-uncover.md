# uncover in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn uncover(&self, text: &str) -> String
```

## Source

```
    fn uncover(&self, text: &str) -> String { self.0.iter().enumerate().fold(text.to_string(), |t, (n, s)| t.replace(&format!("{STANDS_FOR}_{n}_"), s)) }
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)

[engine/src/cloud.rs, lines 265 to 265](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L265-L265)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
