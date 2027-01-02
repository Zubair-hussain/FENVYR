# own_group in engine/src/proc.rs

[Documentation](../README.md) · Source reference

Outside Windows a program and all it starts share a group that can be ended at once.

## Signature

```
pub fn own_group(cmd: &mut Command)
```

## Source

```
pub fn own_group(cmd: &mut Command) { std::os::unix::process::CommandExt::process_group(cmd, 0); }
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/proc.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)

[engine/src/proc.rs, lines 104 to 104](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs#L104-L104)

## See also

- [engine/src/proc.rs](../source/engine-proc.md)
