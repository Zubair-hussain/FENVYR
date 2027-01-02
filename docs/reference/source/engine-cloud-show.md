# show in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn show(&self, now: Result<Value>) -> Value
```

## Source

```
    fn show(&self, now: Result<Value>) -> Value {
        let mut v = json!({ "connected": true, "address": self.address, "models": models() });
        match now { Ok(a) => { v["until"] = a["until"].clone(); v["used"] = a["used"].clone(); } Err(e) => v["problem"] = json!(format!("{e:#}")) }
        v
    }
```

[engine/src/cloud.rs, lines 87 to 91](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L87-L91)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
