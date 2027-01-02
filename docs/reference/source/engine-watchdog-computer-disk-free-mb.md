# disk_free_mb in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn disk_free_mb(p: &Path) -> Option<u64>
```

## Source

```
    pub fn disk_free_mb(p: &Path) -> Option<u64> {
        let w: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect();
        let mut free = 0;
        (unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) } != 0).then_some(free >> 20)
    }
```

[engine/src/watchdog/computer.rs, lines 161 to 165](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L161-L165)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
