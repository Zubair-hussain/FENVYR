# saved in engine/src/skill.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn saved(r: &Repo, s: &Skill) -> PathBuf
```

## Source

```
fn saved(r: &Repo, s: &Skill) -> PathBuf { app_dir().join("skills").join(&r.short).join(format!("{}-{}.md", s.name(), &r.commit[..8])) }
```

## Called from

- [engine/src/skill.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs)

[engine/src/skill.rs, lines 49 to 49](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs#L49-L49)

## See also

- [engine/src/skill.rs](../source/engine-skill.md)
