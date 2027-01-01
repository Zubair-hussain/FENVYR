# function in engine/src/fix.rs

[Documentation](../README.md) · Source reference

The function around the error, or a wide window if there is none.

## Signature

```
fn function(text: &str, lang: Lang, ix: &Index, t: &Diagnostic, max: usize) -> Window
```

## Source

```
    fn function(text: &str, lang: Lang, ix: &Index, t: &Diagnostic, max: usize) -> Window {
        let wide = Window::around(text, t.line, 15);
        let Some(s) = ix.enclosing(&t.file, t.line).filter(|s| s.kind == "function") else { return wide };
        let start = s.line as usize - 1;
        let lines: Vec<&str> = text.split('\n').collect();
        if start >= lines.len() { return wide; }
        let end = if lang == Lang::Python {
            let ind = |l: &str| l.len() - l.trim_start().len();
            let base = ind(lines[start]);
            (start + 1..lines.len()).find(|&i| !lines[i].trim().is_empty() && ind(lines[i]) <= base && !lines[i].trim_start().starts_with(')')).unwrap_or(lines.len())
        } else {
            let from: usize = lines[..start].iter().map(|l| l.len() + 1).sum();
            let x = lex(text.as_bytes(), lang);
            let (mut depth, mut end) = (0i32, None);
            for (i, b) in text.bytes().enumerate().skip(from) {
                if x.kinds[i] != Kind::Code { continue; }
                match b { b'{' => depth += 1, b'}' => { depth -= 1; if depth <= 0 { end = Some(i); break; } } _ => {} }
            }
            end.map_or(lines.len(), |e| text.as_bytes()[..e].iter().filter(|&&b| b == b'\n').count() + 1)
        };
        if (t.line as usize) > end || end - start > max { return wide; }
        Window { start, end }
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 329 to 351](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L329-L351)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
