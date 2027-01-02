# memory_free in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn memory_free() -> Option<u32>
```

## Source

```
    pub fn memory_free() -> Option<u32> {
        let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        m.dwLength = std::mem::size_of_val(&m) as u32;
        (unsafe { GlobalMemoryStatusEx(&mut m) } != 0 && m.ullTotalPhys > 0).then(|| (m.ullAvailPhys * 100 / m.ullTotalPhys) as u32)
    }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 155 to 159](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L155-L159)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
