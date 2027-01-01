# shipped in engine/src/docs.rs

[Documentation](../README.md) · Source reference

The manuals that came with the program, next to it in docs/manuals.pack.

## Signature

```
fn shipped() -> Option<std::path::PathBuf>
```

## Source

```
fn shipped() -> Option<std::path::PathBuf> { Some(std::env::current_exe().ok()?.canonicalize().ok()?.parent()?.join("docs").join("manuals.pack")).filter(|p| p.is_file()) }
```

## Called from

- [engine/src/docs.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)

[engine/src/docs.rs, lines 85 to 85](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L85-L85)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
