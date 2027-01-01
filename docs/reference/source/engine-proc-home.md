# home in engine/src/proc.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn home() -> Option<PathBuf>
```

## Source

```
pub fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}
```

[engine/src/proc.rs, lines 29 to 31](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs#L29-L31)

## See also

- [engine/src/proc.rs](../source/engine-proc.md)
