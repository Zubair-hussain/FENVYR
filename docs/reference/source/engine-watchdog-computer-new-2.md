# new in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn new(pid: u32, _group: bool) -> Program
```

## Source

```
        pub fn new(pid: u32, _group: bool) -> Program {
            let h = unsafe { OpenProcess(PROCESS_SUSPEND_RESUME | PROCESS_TERMINATE, 0, pid) };
            Program { pid, handle: (!h.is_null()).then_some(Owned(h)) }
        }
```

[engine/src/watchdog/computer.rs, lines 83 to 86](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L83-L86)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
