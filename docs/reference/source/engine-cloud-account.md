# account in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn account() -> Option<Account>
```

## Source

```
pub fn account() -> Option<Account> {
    let a: Account = serde_json::from_str(&std::fs::read_to_string(file()).ok()?).ok()?;
    Account::new(&a.address, &a.key).ok()
}
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/cloud.rs, lines 39 to 42](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L39-L42)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
