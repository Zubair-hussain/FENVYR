# behave in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

Fewer processor cores for Fenvyr and for everything it starts.

## Signature

```
pub fn behave(percent: u32) -> bool
```

## Source

```
    pub fn behave(percent: u32) -> bool {
        let n = (cores() * percent as usize / 100).max(1);
        // Other programs get the processor first. What we start inherits this.
        unsafe { libc::nice(10); }
        let done = keep_to(n);
        let _ = rayon::ThreadPoolBuilder::new().num_threads(n).build_global();
        for name in ["CARGO_BUILD_JOBS", "GOMAXPROCS", "OMP_NUM_THREADS", "LLAMA_ARG_THREADS"] { if std::env::var_os(name).is_none() { std::env::set_var(name, n.to_string()); } }
        done
    }
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 205 to 213](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L205-L213)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
