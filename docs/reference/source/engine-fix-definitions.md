# definitions in engine/src/fix.rs

[Documentation](../README.md) · Source reference

Definitions of the names used near the error, found through the index.

## Signature

```
fn definitions(&self, t: &Diagnostic, code: &str) -> String
```

## Source

```
    fn definitions(&self, t: &Diagnostic, code: &str) -> String {
        let mut names: Vec<String> = vec![];
        for s in [t.message.as_str(), t.text.as_str(), code] { words(s.as_bytes(), false, |w| if w.len() > 2 && !names.iter().any(|n| n == w) { names.push(w.into()) }); }
        let mut out = String::new();
        for n in names.iter().take(60) {
            for (s, file) in self.ix.symbol(n, 2) {
                if file == t.file && s.line.abs_diff(t.line) < 3 { continue; }
                let Ok(src) = read_text(&self.root.join(file)) else { continue };
                let body: Vec<&str> = src.lines().skip(s.line as usize - 1).take(8).collect();
                out += &format!("// {file}:{}\n{}\n", s.line, body.join("\n"));
                if out.len() > 2500 { return out.chars().take(2500).collect::<String>() + "\n"; }
            }
        }
        out
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 187 to 201](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L187-L201)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
