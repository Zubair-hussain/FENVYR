# verify in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn verify(&self, t: &Diagnostic, goal: &Goal, changes: &[(String, Vec<u8>, Vec<u8>)], w: Option<&Window>) -> Result<(String, String)>
```

## Source

```
    fn verify(&self, t: &Diagnostic, goal: &Goal, changes: &[(String, Vec<u8>, Vec<u8>)], w: Option<&Window>) -> Result<(String, String)> {
        let before = match goal {
            Goal::Command { argv, before } => {
                let o = run_command(self.root, argv)?;
                if o.ok { return Ok((format!("`{}` passes", argv.join(" ")), String::new())); }
                let text = format!("{}\n{}", o.stdout, o.stderr);
                let now = self.failure(&text);
                // A file that no longer parses also fails differently, so rule that out.
                let broken = check(self.root, self.ix, Some(&t.file), false, &|_| {}).diagnostics.iter().any(|d| d.file == t.file && d.is_error());
                if now != *before && !broken && !now.error.is_empty() { return Ok((MOVED_ON.into(), String::new())); }
                bail!("{}{}", if broken { "the file no longer parses: " } else { "still failing: " }, summary(&text));
            }
            Goal::Check(r) => r,
        };
        let after = check(self.root, self.ix, Some(&t.file), self.trusted, &|_| {});
        if after.ran.len() < before.ran.len() { bail!("the checker could not run after the change: {}", after.skipped.join("; ")); }
        let same = |r: &Report| r.diagnostics.iter().filter(|d| d.key() == t.key()).count();
        if same(&after) >= same(before) { bail!("the same problem is still there: {}", t.message); }
        let known: Vec<_> = before.diagnostics.iter().map(|d| d.key()).collect();
        let fresh: Vec<&Diagnostic> = after.diagnostics.iter().filter(|d| d.is_error() && !known.contains(&d.key())).collect();
        // Fixing one error often lets the compiler reach errors it had not got
        // to yet. Those are fine, unless they are in the lines just changed.
        let grown = changes.first().map_or(0, |(_, a, b)| b.iter().filter(|&&c| c == b'\n').count() as i64 - a.iter().filter(|&&c| c == b'\n').count() as i64);
        let ours = fresh.iter().find(|d| d.file == t.file && w.is_none_or(|w| (d.line as i64) > w.start as i64 && (d.line as i64) <= w.end as i64 + grown));
        if let Some(d) = ours { bail!("the change causes a new error on line {}: {}", d.line, d.message); }
        let note = if fresh.is_empty() { String::new() } else { format!("{} more error(s) can be seen now that this one is gone.", fresh.len()) };
        Ok((after.ran.last().cloned().unwrap_or_default(), note))
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 216 to 243](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L216-L243)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
