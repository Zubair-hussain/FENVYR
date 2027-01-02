# answer in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn answer(&self, way: &str, body: &str, hidden: &Hidden, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, u64), Failed>
```

## Source

```
    fn answer(&self, way: &str, body: &str, hidden: &Hidden, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, u64), Failed> {
        let (_end, lines) = curl(self.request("/v1/chat/completions", Some(body), 600) + way)?;
        let (mut out, mut shown, mut tokens, mut done) = (String::new(), 0, 0, false);
        let mut other: Vec<String> = vec![];
        loop {
            if cancel.load(Relaxed) { return Err(anyhow!("stopped").into()); }
            let line = match lines.recv_timeout(Duration::from_millis(200)) { Ok(l) => l, Err(RecvTimeoutError::Timeout) => continue, Err(_) => break };
            let Some(data) = line.strip_prefix("data: ") else { if !line.is_empty() && !line.starts_with(':') { other.push(line); } continue };
            if data == "[DONE]" { done = true; continue; }
            let v: Value = serde_json::from_str(data).unwrap_or_default();
            if let Some(e) = v["error"].as_str() { return Err(anyhow!("{e}").into()); }
            if let Some(n) = v["usage"]["completion_tokens"].as_u64() { tokens = n; }
            let Some(t) = v["choices"][0]["delta"]["content"].as_str() else { continue };
            out.push_str(t);
            // A name that stands for a secret can arrive in pieces. Whole lines never cut one.
            let end = if hidden.0.is_empty() { out.len() } else { out.rfind('\n').map_or(0, |i| i + 1) };
            if end > shown { on(&hidden.uncover(&out[shown..end])); shown = end; }
        }
        let last = other.pop().unwrap_or_default();
        if status(&last) != "200" { return Err(failed(status(&last), &other.join("\n"))); }
        if !done { return Err(anyhow!("the connection ended in the middle of an answer").into()); }
        if shown < out.len() { on(&hidden.uncover(&out[shown..])); }
        let out = hidden.uncover(&out);
        // Otherwise a repair could write the name over the real secret.
        if !hidden.0.is_empty() && out.contains(STANDS_FOR) { return Err(anyhow!("the answer changed a password that was hidden from the cloud, so it is not used").into()); }
        Ok((out, tokens))
    }
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)

[engine/src/cloud.rs, lines 160 to 186](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L160-L186)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
