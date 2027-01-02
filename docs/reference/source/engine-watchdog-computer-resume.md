# resume in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn resume(&self)
```

## Source

```
        pub fn resume(&self) { if let Some(h) = &self.handle { unsafe { NtResumeProcess(h.0); } } }
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 88 to 88](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L88-L88)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
