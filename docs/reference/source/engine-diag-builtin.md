# builtin in engine/src/diag.rs

[Documentation](../README.md) · Source reference

Unclosed strings, comments and brackets. Needs no toolchain at all.

## Signature

```
pub fn builtin(root: &Path, path: &str, lang: Lang) -> Option<Diagnostic>
```

## Source

```
pub fn builtin(root: &Path, path: &str, lang: Lang) -> Option<Diagnostic> {
    let src = std::fs::read(root.join(path)).ok()?;
    let x = lex(&src, lang);
    let conditional = matches!(lang, Lang::C | Lang::Cpp | Lang::CSharp) && src.windows(3).any(|w| w == b"#if");
    let (at, msg) = match x.unterminated {
        Some((at, m)) => (at, m.to_string()),
        None if lang.brackets_must_balance() && !conditional => bracket_error(&src, &x)?,
        None => return None,
    };
    let start = src[..at].iter().rposition(|&b| b == b'\n').map_or(0, |p| p + 1);
    Some(diag(path, line_of(&src, at) as u32, (at - start) as u32 + 1, "error", msg, "fenvyr"))
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)

[engine/src/diag.rs, lines 192 to 203](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L192-L203)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
