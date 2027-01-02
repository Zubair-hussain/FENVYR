# end in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn end(&self)
```

## Source

```
        pub fn end(&self) { self.send(libc::SIGKILL); }
```

[engine/src/watchdog/computer.rs, lines 188 to 188](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L188-L188)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
