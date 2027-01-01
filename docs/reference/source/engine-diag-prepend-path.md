# prepend_path in engine/src/diag.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn prepend_path(cmd: &mut Command, dir: &Path)
```

## Source

```
fn prepend_path(cmd: &mut Command, dir: &Path) {
    let mut v = vec![dir.to_path_buf()];
    if let Some(p) = std::env::var_os("PATH") { v.extend(std::env::split_paths(&p)); }
    if let Ok(j) = std::env::join_paths(v) { cmd.env("PATH", j); }
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)

[engine/src/diag.rs, lines 263 to 267](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L263-L267)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
