# guard in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

Puts a program under watch. `own_group` says that it may have started others.

## Signature

```
pub fn guard(child: &Child, kind: Kind, own_group: bool) -> Guard
```

## Source

```
pub fn guard(child: &Child, kind: Kind, own_group: bool) -> Guard {
    let it = Arc::new(Watched { kind, program: Program::new(child.id(), own_group), seen: Mutex::default(), rested_ms: AtomicU64::new(0), stopped: OnceLock::new() });
    lock(&DOG.watched).push(it.clone());
    let work = (kind != Kind::Model).then(|| Work::begin(&it));
    Guard { it, _work: work }
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/proc.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/mod.rs, lines 114 to 119](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L114-L119)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
