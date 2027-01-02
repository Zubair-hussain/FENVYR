# looks_secret in engine/src/watchdog/circuits/secrets.rs

[Documentation](../README.md) · Source reference

`GITHUB_TOKEN`, `AWS_SECRET_ACCESS_KEY` and `DB_PASSWORD`, but not `TOKENIZERS_PARALLELISM`.

## Signature

```
pub fn looks_secret(name: &str) -> bool
```

## Source

```
pub fn looks_secret(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    let words: Vec<&str> = name.split(['_', '-', '.']).collect();
    words.iter().any(|w| matches!(*w, "TOKEN" | "TOKENS" | "SECRET" | "SECRETS" | "PASSWORD" | "PASSWD" | "PASSPHRASE" | "APIKEY" | "CREDENTIAL" | "CREDENTIALS" | "PAT"))
        || words.len() > 1 && words.last() == Some(&"KEY")
        || matches!(name.as_str(), "DATABASE_URL" | "REDIS_URL" | "MONGODB_URI") || name.ends_with("CONNECTION_STRING")
}
```

## Called from

- [engine/src/watchdog/circuits/secrets.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/secrets.rs)

[engine/src/watchdog/circuits/secrets.rs, lines 11 to 17](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/secrets.rs#L11-L17)

## See also

- [engine/src/watchdog/circuits/secrets.rs](../source/engine-watchdog-circuits-secrets.md)
