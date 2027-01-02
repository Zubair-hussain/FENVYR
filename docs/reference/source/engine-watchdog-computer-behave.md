# behave in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn behave(percent: u32) -> bool
```

## Source

```
    pub fn behave(percent: u32) -> bool {
        let name: Vec<u16> = "Local\\FenvyrWatchdog\0".encode_utf16().collect();
        JOB.get_or_init(|| unsafe {
            let h = CreateJobObjectW(std::ptr::null(), name.as_ptr());
            if h.is_null() { return None; }
            let job = Owned(h);
            (AssignProcessToJobObject(h, GetCurrentProcess()) != 0).then_some(job)
        });
        limit_processor(percent)
    }
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 119 to 128](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L119-L128)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
