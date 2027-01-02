# end in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn end(&self)
```

## Source

```
        pub fn end(&self) { if let Some(h) = &self.handle { unsafe { TerminateProcess(h.0, 1); } } }
```

[engine/src/watchdog/computer.rs, lines 89 to 89](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L89-L89)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
