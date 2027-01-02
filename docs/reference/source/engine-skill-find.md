# find in engine/src/skill.rs

[Documentation](../README.md) · Source reference

`frontend-design`, or `anthropics:frontend-design` when several repositories have one.

## Signature

```
pub fn find(call: &str) -> Option<(&'static Repo, &'static Skill)>
```

## Source

```
pub fn find(call: &str) -> Option<(&'static Repo, &'static Skill)> {
    let each = || ALL.iter().flat_map(|r| r.skills.iter().map(move |s| (r, s)));
    each().find(|(_, s)| s.call == call).or_else(|| call.split_once(':').and_then(|(short, name)| each().find(|(r, s)| r.short == short && s.name() == name)))
}
```

[engine/src/skill.rs, lines 44 to 47](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs#L44-L47)

## See also

- [engine/src/skill.rs](../source/engine-skill.md)
