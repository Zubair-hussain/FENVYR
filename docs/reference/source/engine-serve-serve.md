# serve in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn serve(mut engine: Engine) -> Result<()>
```

## Source

```
pub fn serve(mut engine: Engine) -> Result<()> {
    let cancel = engine.cancel.clone();
    let out = Arc::new(Mutex::new(std::io::stdout()));
    let write = { let out = out.clone(); move |v: Value| { let mut o = out.lock().unwrap(); let _ = writeln!(o, "{v}"); let _ = o.flush(); } };
    let also = write.clone();
    let (tx, rx) = std::sync::mpsc::channel::<Value>();
    // Reading on its own thread lets "cancel" arrive while a call is running.
    let stop = cancel.clone();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(|l| l.ok()) {
            match serde_json::from_str::<Value>(&line) {
                Ok(v) if v["method"] == "cancel" => stop.store(true, Ordering::Relaxed),
                // Answered beside the work, so that you can watch the computer while a model runs.
                Ok(v) if v["method"] == "watchdog" => {
                    let write = also.clone();
                    std::thread::spawn(move || write(match watchdog::command(v["params"]["text"].as_str().unwrap_or("").trim()) {
                        Ok(mut r) => { r["as"] = json!("watchdog"); json!({ "id": v["id"], "result": r }) }
                        Err(e) => json!({ "id": v["id"], "error": format!("{e:#}") }),
                    }));
                }
                Ok(v) => { if tx.send(v).is_err() { break; } }
                Err(e) => { let _ = tx.send(json!({ "id": null, "bad": e.to_string() })); }
            }
        }
        stop.store(true, Ordering::Relaxed);
    });
    for req in rx {
        cancel.store(false, Ordering::Relaxed);
        let id = req["id"].clone();
        if let Some(b) = req["bad"].as_str() { write(json!({ "id": id, "error": format!("that is not valid JSON: {b}") })); continue; }
        let emit = |e: &str, v: Value| write(json!({ "id": id, "event": e, "data": v }));
        // One bad file must not end the session.
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| engine.call(req["method"].as_str().unwrap_or(""), &req["params"], &emit)));
        match r {
            Ok(Ok(v)) => write(json!({ "id": id, "result": v })),
            Ok(Err(e)) => write(json!({ "id": id, "error": format!("{e:#}") })),
            Err(_) => { engine.ix = None; write(json!({ "id": id, "error": "the engine hit a bug on this request. It is still running" })) }
        }
    }
    Ok(())
}
```

## Called from

- [engine/src/main.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/main.rs)
- [ui/internal/webapp/webapp_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go)

[engine/src/serve.rs, lines 505 to 545](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L505-L545)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
