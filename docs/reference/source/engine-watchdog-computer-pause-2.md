# pause in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn pause(&self) -> bool
```

## Source

```
        pub fn pause(&self) -> bool { self.send(libc::SIGSTOP) }
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 186 to 186](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L186-L186)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
