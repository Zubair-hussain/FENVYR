# is_repo in engine/src/skill.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn is_repo(name: &str) -> bool
```

## Source

```
pub fn is_repo(name: &str) -> bool { ALL.iter().any(|r| r.short == name) }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/skill.rs, lines 76 to 76](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs#L76-L76)

## See also

- [engine/src/skill.rs](../source/engine-skill.md)
