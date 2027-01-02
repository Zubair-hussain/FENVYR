# new in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn new(address: &str, key: &str) -> Result<Account>
```

## Source

```
    fn new(address: &str, key: &str) -> Result<Account> {
        static SAFE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:https://[A-Za-z0-9.-]+|http://127\.0\.0\.1)(?::\d{1,5})?$").unwrap());
        static KEY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^fv_[A-Za-z0-9_-]{43}$").unwrap());
        let address = address.trim_end_matches('/');
        if !SAFE.is_match(address) { bail!("the address must start with https:// and name only the server"); }
        if !KEY.is_match(key) { bail!("that is not a Fenvyr key. It starts with fv_ and has 46 characters"); }
        Ok(Account { address: address.into(), key: key.into() })
    }
```

[engine/src/cloud.rs, lines 69 to 76](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L69-L76)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
