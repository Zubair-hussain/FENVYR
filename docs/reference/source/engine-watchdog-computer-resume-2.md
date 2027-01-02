# resume in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn resume(&self)
```

## Source

```
        pub fn resume(&self) { self.send(libc::SIGCONT); }
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 187 to 187](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L187-L187)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
