# route in engine/src/serve.rs

[Documentation](../README.md) · Source reference

Where a plain sentence should go.

## Signature

```
fn route(&self, text: &str) -> &'static str
```

## Source

```
    fn route(&self, text: &str) -> &'static str {
        if let Some(m) = create::wants(text) { return m; }
        let Some(ix) = self.ix.as_ref().filter(|ix| ix.files.iter().any(|f| f.lang.is_code())) else { return "chat" };
        static HERE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)\b(?:this|my|our|the)\s+(?:\w+\s+)?(?:project|code\w*|repo\w*|app|file|files|function|class|method|module|test|tests|server|bug|error)\b|\bwhere (?:is|are|do|does)\b|\bwhich (?:file|function|class)\b").unwrap());
        if HERE.is_match(text) { return "ask"; }
        // A name from the project, written the way code writes names.
        let named = text.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| w.len() > 3 && (w.contains('_') || w.chars().skip(1).any(|c| c.is_uppercase()))).any(|w| ix.symbol(w, 1).first().is_some_and(|(s, _)| s.name == w));
        let file = text.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric())).any(|w| w.contains('.') && ix.files.iter().any(|f| f.path == w || f.path.ends_with(&format!("/{w}"))));
        if named || file { "ask" } else { "chat" }
    }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 240 to 249](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L240-L249)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
