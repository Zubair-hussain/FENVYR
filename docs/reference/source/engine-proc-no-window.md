# no_window in engine/src/proc.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn no_window(cmd: &mut Command)
```

## Source

```
pub fn no_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000);
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/proc.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)

[engine/src/proc.rs, lines 71 to 74](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs#L71-L74)

## See also

- [engine/src/proc.rs](../source/engine-proc.md)
