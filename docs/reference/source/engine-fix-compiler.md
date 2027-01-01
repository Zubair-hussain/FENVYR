# compiler in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn compiler(&self, t: &Diagnostic, goal: &Goal) -> Result<(String, String, String)>
```

## Source

```
    fn compiler(&self, t: &Diagnostic, goal: &Goal) -> Result<(String, String, String)> {
        let mut files: HashMap<&str, Vec<&Edit>> = HashMap::new();
        for e in &t.edits { files.entry(&e.file).or_default().push(e); }
        let mut changes = vec![];
        for (f, mut edits) in files {
            let old = std::fs::read(self.root.join(f))?;
            let mut new = old.clone();
            edits.sort_by_key(|e| std::cmp::Reverse(e.start));
            for e in edits {
                if e.start > e.end || e.end > new.len() { bail!("the compiler's fix does not match the file any more"); }
                new.splice(e.start..e.end, e.text.bytes());
            }
            changes.push((f.to_string(), old, new));
        }
        self.try_change(t, goal, changes, None)
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 113 to 128](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L113-L128)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
