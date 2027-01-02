# keep_to in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn keep_to(n: usize) -> bool
```

## Source

```
    fn keep_to(n: usize) -> bool {
        unsafe {
            let size = std::mem::size_of::<libc::cpu_set_t>();
            let (mut old, mut new): (libc::cpu_set_t, libc::cpu_set_t) = (std::mem::zeroed(), std::mem::zeroed());
            if libc::sched_getaffinity(0, size, &mut old) != 0 { return false; }
            for c in (0..libc::CPU_SETSIZE as usize).filter(|c| libc::CPU_ISSET(*c, &old)).take(n) { libc::CPU_SET(c, &mut new); }
            libc::sched_setaffinity(0, size, &new) == 0
        }
    }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 216 to 224](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L216-L224)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
