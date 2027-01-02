# rest in engine/src/watchdog/circuits/gpu.rs

[Documentation](../README.md) · Source reference

Above the heat limit half of the time is a break, and more with every degree.

## Signature

```
pub fn rest(&self, degrees_over: Option<u32>) -> f32
```

## Source

```
    pub fn rest(&self, degrees_over: Option<u32>) -> f32 {
        degrees_over.map_or(self.rest, |d| self.rest.max(0.5 + d as f32 * 0.08)).min(LONGEST)
    }
```

[engine/src/watchdog/circuits/gpu.rs, lines 42 to 44](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs#L42-L44)

## See also

- [engine/src/watchdog/circuits/gpu.rs](../source/engine-watchdog-circuits-gpu.md)
