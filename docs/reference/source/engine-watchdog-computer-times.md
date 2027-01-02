# times in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn times() -> Option<Times>
```

## Source

```
    pub fn times() -> Option<Times> {
        let t = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
        unsafe {
            let (mut idle, mut kernel, mut user) = (std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            if GetSystemTimes(&mut idle, &mut kernel, &mut user) == 0 { return None; }
            let mut ours = 0;
            if let Some(Some(job)) = JOB.get() {
                let mut a: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = std::mem::zeroed();
                if QueryInformationJobObject(job.0, JobObjectBasicAccountingInformation, &mut a as *mut _ as *mut _, std::mem::size_of_val(&a) as u32, std::ptr::null_mut()) != 0 { ours = (a.TotalUserTime + a.TotalKernelTime) as u64; }
            }
            // The kernel's time includes the idle time.
            let total = t(kernel) + t(user);
            Some(Times { busy: total.saturating_sub(t(idle)), total, ours })
        }
    }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 139 to 153](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L139-L153)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
