# names_a_language in engine/src/docs.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn names_a_language(query: &str) -> bool
```

## Source

```
fn names_a_language(query: &str) -> bool {
    // The ending of a file name, as in b.js:2, names no language.
    let low = query.to_lowercase().replace("c++", "cpp").replace("node.js", "nodejs");
    let low = low.split_whitespace().filter(|w| !w.trim_end_matches(['.', '?', '!', ',']).contains('.')).collect::<Vec<_>>().join(" ");
    let w: Vec<String> = low.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(Into::into).collect();
    // "go" is an everyday word, so it needs a word before it that makes it the language.
    let go = w.windows(2).any(|p| p[1] == "go" && matches!(p[0].as_str(), "in" | "a" | "of" | "with"));
    w.len() <= 14 && w.iter().any(|t| if t == "go" { go } else { meant(std::slice::from_ref(t), None).is_some() })
}
```

## Called from

- [engine/src/docs.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)

[engine/src/docs.rs, lines 53 to 61](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L53-L61)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
