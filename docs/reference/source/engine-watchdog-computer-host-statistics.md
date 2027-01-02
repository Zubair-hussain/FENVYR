# host_statistics in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn host_statistics(host: u32, what: i32, out: *mut u32, count: *mut u32) -> i32;
```

## Source

```
            fn host_statistics(host: u32, what: i32, out: *mut u32, count: *mut u32) -> i32;
        }
        const LOAD_OF_PROCESSOR: i32 = 3;
        static HOST: LazyLock<u32> = LazyLock::new(|| unsafe { mach_host_self() });
        // User, system, idle and nice, since the computer was started.
        let (mut t, mut n) = ([0u32; 4], 4);
        if unsafe { host_statistics(*HOST, LOAD_OF_PROCESSOR, t.as_mut_ptr(), &mut n) } != 0 { return None; }
        let total: u64 = t.iter().map(|x| *x as u64).sum();
        Some(Times { busy: total - t[2] as u64, total, ours: 0 })
    }

    pub fn disk_free_mb(p: &Path) -> Option<u64> {
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(p.as_os_str().as_bytes()).ok()?;
        let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
        #[allow(clippy::unnecessary_cast)]
        (unsafe { libc::statvfs(c.as_ptr(), &mut s) } == 0).then(|| (s.f_bavail as u64).saturating_mul(s.f_frsize as u64) >> 20)
    }

    #[cfg(target_os = "linux")]
    fn number(p: PathBuf) -> Option<u32> { std::fs::read_to_string(p).ok()?.trim().parse().ok() }
    #[cfg(target_os = "linux")]
    fn inside(dir: &str) -> impl Iterator<Item = PathBuf> { std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) }

    #[cfg(target_os = "linux")]
    pub fn memory_free() -> Option<u32> {
        let t = std::fs::read_to_string("/proc/meminfo").ok()?;
        let get = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)?.split_whitespace().next()?.parse::<u64>().ok());
        Some((get("MemAvailable:")? * 100 / get("MemTotal:").filter(|t| *t > 0)?) as u32)
    }
    #[cfg(target_os = "linux")]
    pub fn battery() -> (bool, Option<u32>) {
        let b: Vec<PathBuf> = inside("/sys/class/power_supply").filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("BAT"))).collect();
        let on = b.iter().any(|p| std::fs::read_to_string(p.join("status")).is_ok_and(|s| s.trim() == "Discharging"));
        (on, b.iter().filter_map(|p| number(p.join("capacity"))).max())
    }
    #[cfg(target_os = "linux")]
    pub fn processor_heat() -> Option<u32> {
        inside("/sys/class/thermal").filter(|p| std::fs::read_to_string(p.join("type")).is_ok_and(|t| t.contains("pkg_temp") || t.contains("cpu"))).filter_map(|p| number(p.join("temp"))).map(|t| t / 1000).max()
    }
    /// Cards of AMD and some others, as Linux shows them.
    #[cfg(target_os = "linux")]
    pub fn other_graphics() -> (Option<u32>, Option<u32>) {
        let cards: Vec<PathBuf> = inside("/sys/class/drm").map(|p| p.join("device")).collect();
        let heat = cards.iter().flat_map(|c| inside(&c.join("hwmon").to_string_lossy()).collect::<Vec<_>>()).filter_map(|h| number(h.join("temp1_input"))).map(|t| t / 1000).max();
        (cards.iter().filter_map(|c| number(c.join("gpu_busy_percent"))).max(), heat)
    }

    #[cfg(not(target_os = "linux"))]
    pub fn memory_free() -> Option<u32> { percent_after(&ask(Path::new("/usr/bin/memory_pressure"), &["-Q"])?, "free percentage:") }
    #[cfg(not(target_os = "linux"))]
    pub fn battery() -> (bool, Option<u32>) { super::mac_battery(&ask(Path::new("/usr/bin/pmset"), &["-g", "batt"]).unwrap_or_default()) }
    #[cfg(not(target_os = "linux"))]
    pub fn processor_heat() -> Option<u32> { None }
    #[cfg(not(target_os = "linux"))]
    pub fn other_graphics() -> (Option<u32>, Option<u32>) { (ask(Path::new("/usr/sbin/ioreg"), &["-r", "-d", "1", "-w", "0", "-c", "IOAccelerator"]).and_then(|t| percent_after(&t, "\"Device Utilization %\"=")), None) }
}

/// The number that follows `key`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
// … 42 more lines
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 244 to 345](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L244-L345)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
