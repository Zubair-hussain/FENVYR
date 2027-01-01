# go_imports in engine/src/fix.rs

[Documentation](../README.md) · Source reference

Adds missing standard library imports. The model only sees part of the file, so it cannot do this itself, and Go refuses to build without them.

## Signature

```
fn go_imports(src: &str, eol: &str) -> String
```

## Source

```
fn go_imports(src: &str, eol: &str) -> String {
    const STD: &[&str] = &["bufio", "bytes", "context", "encoding/json", "errors", "fmt", "io", "log", "maps", "math", "net/http", "os", "path/filepath", "slices", "sort", "strconv", "strings", "sync", "time", "unicode", "unicode/utf8"];
    let code = lex(src.as_bytes(), Lang::Go).mask(src.as_bytes(), &[Kind::Code]);
    let missing: Vec<String> = STD.iter().filter(|p| {
        let name = p.rsplit('/').next().unwrap_or(p);
        let used = Regex::new(&format!(r"(?:^|[^\w.]){name}\.[A-Z]")).unwrap().is_match(&code);
        let local = Regex::new(&format!(r"\b{name}\b\s*(?::=|,|=[^=]|\s[\w*\[])")).unwrap().is_match(&code);
        used && !local && !src.contains(&format!("\"{p}\""))
    }).map(|p| format!("\"{p}\"")).collect();
    if missing.is_empty() { return src.to_string(); }
    if let Some(i) = src.find("import (") {
        let at = i + "import (".len();
        return format!("{}{}{}", &src[..at], missing.iter().map(|m| format!("{eol}\t{m}")).collect::<String>(), &src[at..]);
    }
    let Some(m) = Regex::new(r"(?m)^package \w+[^\r\n]*").unwrap().find(src) else { return src.to_string() };
    let add = if missing.len() == 1 { format!("{eol}{eol}import {}", missing[0]) } else { format!("{eol}{eol}import ({}{eol})", missing.iter().map(|m| format!("{eol}\t{m}")).collect::<String>()) };
    format!("{}{add}{}", &src[..m.end()], &src[m.end()..])
}
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 375 to 392](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L375-L392)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
