# pause in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn pause(&self) -> bool
```

## Source

```
        pub fn pause(&self) -> bool { self.handle.as_ref().is_some_and(|h| unsafe { NtSuspendProcess(h.0) } >= 0) }
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 87 to 87](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L87-L87)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
