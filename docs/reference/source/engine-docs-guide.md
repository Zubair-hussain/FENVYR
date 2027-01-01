# guide in engine/src/docs.rs

[Documentation](../README.md) · Source reference

Guide entries whose key appears in the error text, best match first.

## Signature

```
pub fn guide(text: &str, lang: Option<&str>) -> Vec<Doc>
```

## Source

```
pub fn guide(text: &str, lang: Option<&str>) -> Vec<Doc> {
    let low = text.to_lowercase();
    let mut v: Vec<(usize, &Entry)> = GUIDE.iter().filter_map(|e| {
        let k = e.keys.iter().filter(|k| low.contains(k.as_str())).map(|k| k.len()).max()?;
        if let Some(l) = lang { if e.lang != "git" && !related(&e.lang, l) { return None; } }
        Some((k + if lang == Some(e.lang.as_str()) { 3 } else { 0 }, e))
    }).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    v.into_iter().take(3).map(|(_, e)| Doc { title: e.title.clone(), source: format!("Fenvyr guide ({})", e.lang), body: e.body.clone() }).collect()
}
```

## Called from

- [engine/src/docs.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/docs.rs, lines 32 to 41](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L32-L41)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
