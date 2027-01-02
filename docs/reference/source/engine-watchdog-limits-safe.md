# safe in engine/src/watchdog/limits.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn safe(mut self) -> Limits
```

## Source

```
    fn safe(mut self) -> Limits {
        self.cpu = self.cpu.clamp(*LOAD.start(), *LOAD.end());
        self.gpu = self.gpu.clamp(*LOAD.start(), *LOAD.end());
        self.heat = self.heat.clamp(*HEAT.start(), *HEAT.end());
        self
    }
```

[engine/src/watchdog/limits.rs, lines 33 to 38](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs#L33-L38)

## See also

- [engine/src/watchdog/limits.rs](../source/engine-watchdog-limits.md)
