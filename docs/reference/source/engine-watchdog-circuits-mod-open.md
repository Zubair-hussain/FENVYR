# open in engine/src/watchdog/circuits/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn open(&mut self, state: State) -> bool
```

## Source

```
    pub fn open(&mut self, state: State) -> bool {
        self.bad = if state == State::Open { self.bad + 1 } else { 0 };
        self.bad >= self.needs
    }
```

[engine/src/watchdog/circuits/mod.rs, lines 43 to 46](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/mod.rs#L43-L46)

## See also

- [engine/src/watchdog/circuits/mod.rs](../source/engine-watchdog-circuits-mod.md)
