# page in engine/src/skill.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn page(r: &Repo, s: &Skill) -> String
```

## Source

```
pub fn page(r: &Repo, s: &Skill) -> String { format!("https://github.com/{}/blob/{}/{}", r.repo, r.commit, s.path) }
```

[engine/src/skill.rs, lines 78 to 78](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs#L78-L78)

## See also

- [engine/src/skill.rs](../source/engine-skill.md)
