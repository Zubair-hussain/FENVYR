# other_graphics in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn other_graphics() -> (Option<u32>, Option<u32>)
```

## Source

```
    pub fn other_graphics() -> (Option<u32>, Option<u32>) { (ask(Path::new("/usr/sbin/ioreg"), &["-r", "-d", "1", "-w", "0", "-c", "IOAccelerator"]).and_then(|t| percent_after(&t, "\"Device Utilization %\"=")), None) }
```

[engine/src/watchdog/computer.rs, lines 299 to 299](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L299-L299)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
