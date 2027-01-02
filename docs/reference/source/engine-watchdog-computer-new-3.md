# new in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn new(pid: u32, group: bool) -> Program
```

## Source

```
        pub fn new(pid: u32, group: bool) -> Program { Program { pid: pid as i32, group } }
```

[engine/src/watchdog/computer.rs, lines 184 to 184](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L184-L184)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
