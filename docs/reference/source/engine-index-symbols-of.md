# symbols_of in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn symbols_of(src: &[u8], lang: Lang) -> Vec<(String, &'static str, u32)>
```

## Source

```
pub fn symbols_of(src: &[u8], lang: Lang) -> Vec<(String, &'static str, u32)> {
    if !SYMBOLS.iter().any(|r| r.langs.contains(&lang)) { return vec![]; }
    let code = lex(src, lang).names(src);
    let mut out = vec![];
    for r in SYMBOLS.iter().filter(|r| r.langs.contains(&lang)) {
        let (mut at, mut line) = (0, 1u32);
        for c in r.re.captures_iter(&code) {
            let m = c.get(1).unwrap();
            if matches!(m.as_str(), "if" | "for" | "while" | "switch" | "return" | "catch" | "else") { continue; }
            line += code.as_bytes()[at..m.start()].iter().filter(|&&b| b == b'\n').count() as u32;
            at = m.start();
            out.push((m.as_str().to_string(), r.kind, line));
        }
    }
    out.sort_by_key(|s| s.2);
    out
}
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/index.rs, lines 154 to 170](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L154-L170)

## See also

- [engine/src/index.rs](../source/engine-index.md)
