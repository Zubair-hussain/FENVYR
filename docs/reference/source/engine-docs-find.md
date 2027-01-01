# find in engine/src/docs.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn find(query: &str, lang: Option<&str>, manuals: bool) -> Vec<Doc>
```

## Source

```
fn find(query: &str, lang: Option<&str>, manuals: bool) -> Vec<Doc> {
    static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bE\d{4}\b").unwrap());
    static GO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:[a-z]\w*/)*[a-z]\w*(?:\.[A-Z]\w*){1,2}$").unwrap());
    let mut out = guide(query, lang);
    if let (Some(c), Some(exe)) = (CODE.find(query), which("rustc")) {
        if let Ok(o) = run(Command::new(exe).args(["--explain", c.as_str()]), Path::new("."), None, Duration::from_secs(20)) {
            if o.ok { out.push(Doc { title: format!("{}: the Rust compiler's explanation", c.as_str()), source: "rustc --explain".into(), body: o.stdout.trim().into() }); }
        }
    }
    let q = query.trim().trim_end_matches("()");
    if GO.is_match(q) && lang.is_none_or(|l| l == "go") {
        if let Some(exe) = which("go") {
            if let Ok(o) = run(Command::new(exe).args(["doc", q]).env("GOTOOLCHAIN", "local").env("GOPROXY", "off"), &std::env::temp_dir(), None, Duration::from_secs(20)) {
                if o.ok { out.push(Doc { title: q.into(), source: "go doc".into(), body: o.stdout.trim().into() }); }
            }
        }
    }
    out.extend(user_docs(query, lang, 3, manuals));
    out
}
```

[engine/src/docs.rs, lines 63 to 82](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L63-L82)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
