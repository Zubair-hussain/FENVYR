# no_window in engine/src/proc.rs

[Documentation](../README.md) · Source reference

For heavy work. Your other programs get the processor first.

## Signature

```
pub fn no_window(cmd: &mut Command)
```

## Source

```
pub fn no_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/proc.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)

[engine/src/proc.rs, lines 85 to 88](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs#L85-L88)

## See also

- [engine/src/proc.rs](../source/engine-proc.md)
