# launch in engine/src/model.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn launch(exe: &std::path::Path, file: &ModelFile, gpu: &str) -> Result<Server>
```

## Source

```
    fn launch(exe: &std::path::Path, file: &ModelFile, gpu: &str) -> Result<Server> {
        let port = std::net::TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
        let key = random_key();
        let mut cmd = Command::new(exe);
        // The key goes through the environment: arguments are visible to other programs.
        cmd.args(["--host", "127.0.0.1", "--port", &port.to_string(), "-c", &CONTEXT.to_string(), "-ngl", gpu, "-np", "1", "--no-webui", "-m"]).arg(&file.path)
            .env("LLAMA_API_KEY", &key).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        // A larger model leaves less room for its memory of the conversation, so that is packed.
        if file.bytes > 2_000_000_000 { cmd.args(["-fa", "on", "-ctk", "q8_0", "-ctv", "q8_0"]); }
        if gpu != "0" { if let Some(d) = device(exe) { cmd.args(["--device", &d]); } }
        watchdog::hide_secrets(&mut cmd);
        no_window(&mut cmd);
        let child = cmd.spawn().context("cannot start llama-server")?;
        let job = tie_to_us(&child);
        let agent = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(5)).timeout_read(Duration::from_secs(180)).build();
        let guard = watchdog::guard(&child, Kind::Model, false);
        let _work = guard.work();
        let mut m = Server { child, guard, _job: job, port, key, agent };
        let start = Instant::now();
        loop {
            if m.agent.get(&format!("http://127.0.0.1:{port}/health")).call().is_ok() { break; }
            if let Some(why) = m.guard.stopped() { bail!("{why}"); }
            if let Some(s) = m.child.try_wait()? { bail!("the model server stopped while loading ({s})"); }
            if start.elapsed() > Duration::from_secs(120) + m.guard.rested() { bail!("the model took longer than 2 minutes to load"); }
            std::thread::sleep(Duration::from_millis(100));
        }
        // A full graphics card loads a model and then fails at the first question, so one is asked here.
        if gpu != "0" {
            if let Err(e) = m.answer(&[("user", "word ".repeat(150))], 0.0, 1, json!({}), &AtomicBool::new(false), &mut |_| {}) {
                match m.guard.stopped() { Some(why) => bail!("{why}"), None => return Err(e) }
            }
        }
        Ok(m)
    }
```

## Called from

- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)

[engine/src/model.rs, lines 86 to 119](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L86-L119)

## See also

- [engine/src/model.rs](../source/engine-model.md)
