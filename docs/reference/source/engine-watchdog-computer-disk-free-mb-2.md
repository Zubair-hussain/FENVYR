# disk_free_mb in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn disk_free_mb(p: &Path) -> Option<u64>
```

## Source

```
    pub fn disk_free_mb(p: &Path) -> Option<u64> {
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(p.as_os_str().as_bytes()).ok()?;
        let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
        #[allow(clippy::unnecessary_cast)]
        (unsafe { libc::statvfs(c.as_ptr(), &mut s) } == 0).then(|| (s.f_bavail as u64).saturating_mul(s.f_frsize as u64) >> 20)
    }
```

[engine/src/watchdog/computer.rs, lines 255 to 261](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L255-L261)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
