# helper in engine/src/proc.rs

[Documentation](../README.md) · Source reference

For a small program that mostly waits, such as curl. At the low priority of heavy work it got no turn for half a minute while other programs were busy.

## Signature

```
pub fn helper(cmd: &mut Command)
```

## Source

```
pub fn helper(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(CREATE_NO_WINDOW);
}
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/proc.rs, lines 95 to 98](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs#L95-L98)

## See also

- [engine/src/proc.rs](../source/engine-proc.md)
