# sleeper in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn sleeper() -> Child
```

## Source

```
    fn sleeper() -> Child { let mut c = if cfg!(windows) { let mut c = Command::new("ping"); c.args(["-n", "30", "127.0.0.1"]); c } else { let mut c = Command::new("sleep"); c.arg("30"); c }; c.stdout(std::process::Stdio::null()).spawn().unwrap() }
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/mod.rs, lines 282 to 282](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L282-L282)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
