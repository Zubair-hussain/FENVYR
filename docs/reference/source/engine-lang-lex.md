# lex in engine/src/lang.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn lex(src: &[u8], lang: Lang) -> Lexed
```

## Source

```
pub fn lex(src: &[u8], lang: Lang) -> Lexed {
    let n = src.len();
    let mut kinds = vec![Kind::Code; n];
    let mut unterminated = None;
    let slash = matches!(lang, C | Cpp | Rust | Go | JavaScript | Jsx | TypeScript | Tsx | Java | CSharp | Kotlin | Swift | Php | Css);
    let hash = matches!(lang, Python | Ruby | Shell | Yaml | Toml | Php | Text);
    let quotes = lang.is_code() || matches!(lang, Json | Yaml | Toml | Css);
    // Open `${` blocks inside template literals: brace depth of each.
    let mut templates: Vec<usize> = Vec::new();
    let mut i = 0;

    macro_rules! fill { ($a:expr, $b:expr, $k:expr) => {{ let e = ($b).min(n); kinds[$a..e].fill($k); e }}; }

    while i < n {
        let c = src[i];
        let rest = &src[i..];
        // ---- comments
        if (slash && lang != Css && rest.starts_with(b"//"))
            || (hash && c == b'#' && !(lang == Shell && i > 0 && !src[i - 1].is_ascii_whitespace()) && !(lang == Php && rest.starts_with(b"#[")))
            || (lang == Sql && rest.starts_with(b"--"))
        {
            let end = memchr(b'\n', src, i).unwrap_or(n);
            i = fill!(i, end, Kind::Comment);
            continue;
        }
        if (slash || lang == Sql) && rest.starts_with(b"/*") {
            let nested = matches!(lang, Rust | Swift | Kotlin);
            let (mut j, mut depth) = (i + 2, 1);
            while j < n && depth > 0 {
                if src[j..].starts_with(b"*/") { depth -= 1; j += 2; }
                else if nested && src[j..].starts_with(b"/*") { depth += 1; j += 2; }
                else { j += 1; }
            }
            if depth > 0 { unterminated.get_or_insert((i, "block comment is never closed")); }
            i = fill!(i, j, Kind::Comment);
            continue;
        }
        if !quotes { i += 1; continue; }
        // ---- raw and multi-line strings
        if lang == Python || lang == Kotlin || lang == Swift || lang == Java || lang == Toml {
            let q: Option<&[u8]> = if rest.starts_with(b"\"\"\"") { Some(b"\"\"\"") }
                else if (lang == Python || lang == Toml) && rest.starts_with(b"'''") { Some(b"'''") } else { None };
            if let Some(q) = q {
                let mut j = i + 3;
                while j < n && !src[j..].starts_with(q) { j += if src[j] == b'\\' { 2 } else { 1 }; }
                if j >= n { unterminated.get_or_insert((i, "triple-quoted string is never closed")); }
                i = fill!(i, j + 3, Kind::Str);
                continue;
            }
        }
        let prev_ident = i > 0 && (src[i - 1].is_ascii_alphanumeric() || src[i - 1] == b'_');
        if lang == Rust && (c == b'r' || rest.starts_with(b"br")) && !prev_ident {
            let mut j = i + if c == b'b' { 2 } else { 1 };
            let h0 = j;
            while j < n && src[j] == b'#' { j += 1; }
            let hashes = j - h0;
            if j < n && src[j] == b'"' {
                let mut close = vec![b'"'];
                close.resize(1 + hashes, b'#');
                let end = find(src, &close, j + 1);
// … 93 more lines
```

[engine/src/lang.rs, lines 107 to 259](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L107-L259)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
