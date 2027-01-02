# name in engine/src/skill.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn name(&self) -> &str
```

## Source

```
    fn name(&self) -> &str { self.call.rsplit(':').next().unwrap_or(&self.call) }
```

[engine/src/skill.rs, lines 40 to 40](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs#L40-L40)

## See also

- [engine/src/skill.rs](../source/engine-skill.md)
