# graphics in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

Load and temperature of the busiest graphics card. NVIDIA&#x27;s tool is asked again each time: some drivers answer only the first question of a run that repeats itself.

## Signature

```
pub fn graphics() -> (Option<u32>, Option<u32>)
```

## Source

```
pub fn graphics() -> (Option<u32>, Option<u32>) {
    static NVIDIA: LazyLock<Option<PathBuf>> = LazyLock::new(|| which("nvidia-smi"));
    let nvidia = NVIDIA.as_ref().and_then(|exe| ask(exe, &["--query-gpu=utilization.gpu,temperature.gpu", "--format=csv,noheader,nounits"])).map(|t| nvidia(&t));
    nvidia.filter(|g| g.0.is_some() || g.1.is_some()).unwrap_or_else(other_graphics)
}
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 23 to 27](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L23-L27)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
