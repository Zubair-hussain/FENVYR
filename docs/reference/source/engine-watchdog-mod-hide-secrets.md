# hide_secrets in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

Hides passwords and keys from a program before it starts.

## Signature

```
pub fn hide_secrets(cmd: &mut Command)
```

## Source

```
pub fn hide_secrets(cmd: &mut Command) {
    let n = secrets::hide(cmd, std::env::vars_os().filter_map(|(k, _)| k.into_string().ok()), &limits().keep_env);
    if n > 0 && !DOG.hidden.swap(true, Relaxed) { logs::write(Entry::SecretsHidden { count: n }); }
}
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/proc.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)

[engine/src/watchdog/mod.rs, lines 122 to 125](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L122-L125)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
