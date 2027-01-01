# setup in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn setup(files: &[(&str, &str)]) -> (tempfile::TempDir, Index)
```

## Source

```
    fn setup(files: &[(&str, &str)]) -> (tempfile::TempDir, Index) {
        let d = tempfile::tempdir().unwrap();
        for (p, s) in files { std::fs::write(d.path().join(p), s).unwrap(); }
        let ix = Index::refresh(d.path(), None, &|_, _| {}).unwrap().0;
        (d, ix)
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 464 to 469](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L464-L469)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
