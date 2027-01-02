# times in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn times() -> Option<Times>
```

## Source

```
    pub fn times() -> Option<Times> {
        extern "C" {
            fn mach_host_self() -> u32;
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
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 241 to 253](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L241-L253)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
