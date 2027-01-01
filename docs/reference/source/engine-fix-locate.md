# locate in engine/src/fix.rs

[Documentation](../README.md) · Source reference

Turns the output of a failing command into a place to start fixing.

## Signature

```
pub fn locate(&self, output: &str) -> Result<Diagnostic>
```

## Source

```
    pub fn locate(&self, output: &str) -> Result<Diagnostic> {
        let message = summary(output);
        // What the test expected is often the only clue to a logic mistake.
        let tests: Vec<String> = trace(self.root, self.ix, output).into_iter().filter(|f| f.in_project && !f.text.is_empty() && is_test(&f.file, &f.text)).map(|f| format!("this must hold: {}", f.text)).take(3).collect();
        let help = tests.join("\n");
        let mk = |file: &str, line: u32| Diagnostic { file: file.into(), line, col: 1, severity: "error".into(), code: String::new(), message: message.clone(), source: "command".into(), help: help.clone(), edits: vec![],
            text: read_text(&self.root.join(file)).ok().and_then(|t| t.lines().nth(line as usize - 1).map(|l| l.trim().to_string())).unwrap_or_default() };
        let mut frames: Vec<_> = trace(self.root, self.ix, output).into_iter().filter(|f| f.in_project && f.line > 0).collect();
        // Python prints the innermost call last, the others print it first.
        if output.contains("Traceback (most recent call last)") { frames.reverse(); }
        if let Some(f) = frames.iter().find(|f| !is_test(&f.file, &f.text)) { return Ok(mk(&f.file, f.line)); }
        // A failed test names the test, not the bug: follow it to the code it calls.
        for f in &frames {
            let src = read_text(&self.root.join(&f.file)).unwrap_or_default();
            let near: Vec<&str> = src.lines().skip((f.line as usize).saturating_sub(12)).take(14).collect();
            let mut names = vec![];
            for l in near.iter().rev() { words(l.as_bytes(), false, |w| if !names.contains(&w.to_string()) { names.push(w.to_string()) }); }
            for n in names { if let Some((s, file)) = self.ix.symbol(&n, 5).into_iter().find(|(s, file)| s.kind == "function" && !is_test(file, "")) { return Ok(mk(file, s.line)); } }
        }
        bail!("the output does not name a file in this project. Say where to look with --at file:line")
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/fix.rs, lines 250 to 270](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L250-L270)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
