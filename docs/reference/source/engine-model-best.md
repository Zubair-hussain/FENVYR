# best in engine/src/model.rs

[Documentation](../README.md) · Source reference

Code questions go to a coding model, everything else to a general one. With only one kind installed, that one answers both.

## Signature

```
pub fn best(code: bool) -> Option<ModelFile>
```

## Source

```
pub fn best(code: bool) -> Option<ModelFile> {
    let all = installed();
    all.iter().rev().find(|m| m.name.to_lowercase().contains("cod") == code).or(all.last()).cloned()
}
```

[engine/src/model.rs, lines 36 to 39](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L36-L39)

## See also

- [engine/src/model.rs](../source/engine-model.md)
