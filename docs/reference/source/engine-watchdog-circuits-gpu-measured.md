# measured in engine/src/watchdog/circuits/gpu.rs

[Documentation](../README.md) · Source reference

One new measurement. Single ones jump between nothing and everything, because they fall into a break or not. So their running average counts, and the steps are small and as large up as down: anything else turns the jumps into breaks.

## Signature

```
pub fn measured(&mut self, now: u32, limit: u32)
```

## Source

```
    pub fn measured(&mut self, now: u32, limit: u32) {
        let load = self.load.map_or(now as f32, |l| l * 0.8 + now as f32 * 0.2);
        self.load = Some(load);
        // While a model loads, the card is quiet and breaks would only waste time.
        let least = if self.usual && load > QUIET { 1.0 - limit as f32 / 100.0 } else { 0.0 };
        // A little below the limit, so that the average ends up under it.
        let over = (load - (limit as f32 - 5.0)) / 100.0;
        self.rest = (self.rest + over * 0.1).clamp(least, LONGEST);
    }
```

## Called from

- [engine/src/watchdog/circuits/gpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/gpu.rs, lines 31 to 39](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs#L31-L39)

## See also

- [engine/src/watchdog/circuits/gpu.rs](../source/engine-watchdog-circuits-gpu.md)
