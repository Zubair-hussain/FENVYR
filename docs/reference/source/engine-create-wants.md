# wants in engine/src/create.rs

[Documentation](../README.md) · Source reference

What a plain sentence asks for: a picture, a video, or neither.

## Signature

```
pub fn wants(text: &str) -> Option<&'static str>
```

## Source

```
pub fn wants(text: &str) -> Option<&'static str> {
    static ASK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\s*(?:please\s+|hey\s+|now\s+|can you\s+|could you\s+|i want you to\s+)*(?:make|create|draw|generate|paint|design|give me|show me)\b(.*)").unwrap());
    static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:component|function|class|code|script|react|css|html|api|endpoint|upload\w*|loader|tag|element|method|struct|module|button|page|parser|player|processing|resiz\w*)\b").unwrap());
    static VIDEO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:video|clip|film|movie|reel)s?\b").unwrap());
    static PICTURE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:image|picture|photo|drawing|painting|illustration|poster|wallpaper|logo|portrait|landscape)s?\b").unwrap());
    let rest = ASK.captures(text)?.get(1)?.as_str().to_string();
    if CODE.is_match(&rest) { return None; }
    if VIDEO.is_match(&rest) { return Some("video"); }
    (PICTURE.is_match(&rest) || Regex::new(r"(?i)^\s*(?:please\s+|can you\s+|could you\s+)*(?:draw|paint)\b").unwrap().is_match(text)).then_some("image")
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/create.rs, lines 304 to 313](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L304-L313)

## See also

- [engine/src/create.rs](../source/engine-create.md)
