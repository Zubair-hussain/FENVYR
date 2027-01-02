# send in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn send(&self, signal: i32) -> bool
```

## Source

```
        fn send(&self, signal: i32) -> bool { self.pid > 1 && unsafe { libc::kill(if self.group { -self.pid } else { self.pid }, signal) } == 0 }
```

[engine/src/watchdog/computer.rs, lines 185 to 185](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L185-L185)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
