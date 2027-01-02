# end_group in engine/src/proc.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn end_group(child: &Child)
```

## Source

```
pub fn end_group(child: &Child) {
    let _ = Command::new("kill").args(["-9", "--", &format!("-{}", child.id())]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/proc.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)

[engine/src/proc.rs, lines 106 to 108](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs#L106-L108)

## See also

- [engine/src/proc.rs](../source/engine-proc.md)
