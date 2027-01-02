# lock in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

A bug elsewhere must not end the protection, so a poisoned lock is still used.

## Signature

```
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T>
```

## Source

```
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }
```

[engine/src/watchdog/mod.rs, lines 93 to 93](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L93-L93)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
