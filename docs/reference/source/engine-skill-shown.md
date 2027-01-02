# shown in engine/src/skill.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn shown(r: &Repo, s: &Skill) -> Value
```

## Source

```
fn shown(r: &Repo, s: &Skill) -> Value { json!({ "call": s.call, "about": s.about, "repo": r.repo, "saved": saved(r, s).is_file() }) }
```

## Called from

- [engine/src/skill.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs)

[engine/src/skill.rs, lines 51 to 51](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs#L51-L51)

## See also

- [engine/src/skill.rs](../source/engine-skill.md)
