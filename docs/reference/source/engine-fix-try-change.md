# try_change in engine/src/fix.rs

[Documentation](../README.md) · Source reference

Writes the change, checks it, and puts the old files back unless it helped.

## Signature

```
fn try_change(&self, t: &Diagnostic, goal: &Goal, changes: Vec<(String, Vec<u8>, Vec<u8>)>, w: Option<&Window>) -> Result<(String, String, String)>
```

## Source

```
    fn try_change(&self, t: &Diagnostic, goal: &Goal, changes: Vec<(String, Vec<u8>, Vec<u8>)>, w: Option<&Window>) -> Result<(String, String, String)> {
        if changes.iter().all(|(_, a, b)| a == b) { bail!("the answer changed nothing"); }
        let backup = Backup::save(self.root, &changes)?;
        for (f, _, new) in &changes {
            if let Err(e) = std::fs::write(self.root.join(f), new) { backup.restore(self.root)?; return Err(e).with_context(|| format!("cannot write {f}")); }
        }
        match self.verify(t, goal, &changes, w) {
            Ok((by, note)) => Ok((changes.iter().map(|(f, a, b)| diff(f, &String::from_utf8_lossy(a), &String::from_utf8_lossy(b))).collect(), by, note)),
            Err(e) => { backup.restore(self.root)?; Err(e) }
        }
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 204 to 214](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L204-L214)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
