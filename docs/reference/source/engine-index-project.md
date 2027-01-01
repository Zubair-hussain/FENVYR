# project in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn project(files: &[(&str, &str)]) -> tempfile::TempDir
```

## Source

```
    fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        for (p, s) in files { let p = d.path().join(p); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, s).unwrap(); }
        d
    }
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/index.rs, lines 433 to 437](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L433-L437)

## See also

- [engine/src/index.rs](../source/engine-index.md)
