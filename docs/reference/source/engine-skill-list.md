# list in engine/src/skill.rs

[Documentation](../README.md) · Source reference

Without words: the repositories. With words: one repository, or the skills that fit.

## Signature

```
pub fn list(text: &str, all: bool) -> Value
```

## Source

```
pub fn list(text: &str, all: bool) -> Value {
    if all { return json!({ "skills": ALL.iter().flat_map(|r| r.skills.iter().map(|s| json!({ "call": s.call, "about": s.about }))).collect::<Vec<_>>() }); }
    let want = text.trim().trim_start_matches('/').to_lowercase();
    if want.is_empty() {
        let repos: Vec<Value> = ALL.iter().map(|r| json!({ "short": r.short, "repo": r.repo, "about": r.about, "from": r.from, "stars": r.stars, "license": r.license, "count": r.skills.len() })).collect();
        return json!({ "repos": repos, "count": ALL.iter().map(|r| r.skills.len()).sum::<usize>() });
    }
    if let Some(r) = ALL.iter().find(|r| r.short == want || r.repo.to_lowercase() == want) {
        return json!({ "repo": r.repo, "total": r.total, "skills": r.skills.iter().map(|s| shown(r, s)).collect::<Vec<_>>() });
    }
    // A word in the name counts for more than one in the description.
    let words: Vec<&str> = want.split_whitespace().collect();
    let mut hits: Vec<(usize, Value)> = ALL.iter().flat_map(|r| r.skills.iter().map(move |s| (r, s))).filter_map(|(r, s)| {
        let about = s.about.to_lowercase();
        let mut score = 0;
        for w in &words { score += if s.call.contains(w) { 3 } else if about.contains(w) { 1 } else { return None }; }
        Some((score, shown(r, s)))
    }).collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0));
    json!({ "skills": hits.into_iter().take(40).map(|h| h.1).collect::<Vec<_>>() })
}
```

[engine/src/skill.rs, lines 54 to 74](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs#L54-L74)

## See also

- [engine/src/skill.rs](../source/engine-skill.md)
