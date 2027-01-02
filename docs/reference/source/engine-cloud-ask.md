# ask in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn ask(a: &Account, text: &str) -> (Result<String>, String)
```

## Source

```
    fn ask(a: &Account, text: &str) -> (Result<String>, String) {
        let mut seen = String::new();
        let r = a.chat("cloud/fast", &[("system", "You are Fenvyr, a coding assistant that runs on the user's own computer. Be brief.".into()), ("user", text.into())], 0.1, 50, &json!({ "seed": 1 }), &AtomicBool::new(false), &mut |t| seen.push_str(t));
        (r.map(|r| r.0), seen)
    }
```

[engine/src/cloud.rs, lines 295 to 299](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L295-L299)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
