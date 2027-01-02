# command in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

`watchdog`, `watchdog cpu 60` and `watchdog reset`.

## Signature

```
pub fn command(text: &str) -> Result<Value>
```

## Source

```
pub fn command(text: &str) -> Result<Value> {
    if !text.is_empty() {
        let new = limits().change(text)?;
        new.save()?;
        *lock(&DOG.limits) = new;
    }
    let l = limits();
    let mut meter = Meter::new();
    let (gpu, gpu_heat) = computer::graphics();
    sleep(Duration::from_millis(400));
    let r = Reading { cpu: meter.read().map(|c| c.0), gpu, gpu_heat, ..computer::rest_of(&gallery()) };
    let mut all = json!(circuits::all(&r, &l));
    let ok = |name, says| json!({ "name": name, "state": "ok", "says": says });
    all.as_array_mut().unwrap().extend([ok(network::NAME, if crate::cloud::account().is_some() { "models on this computer that contact another one are ended. The cloud is connected: what a cloud model is asked leaves this computer, and is listed in the log" } else { "models that contact another computer are ended" }), ok(secrets::NAME, "passwords and keys in your environment are hidden from programs")]);
    Ok(json!({ "limits": l, "now": r, "circuits": all, "recent": logs::recent(5), "log": logs::file() }))
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/watchdog/mod.rs, lines 262 to 277](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L262-L277)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
