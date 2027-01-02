# answer in engine/src/model.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn answer(&self, messages: &[(&str, String)], temperature: f32, max_tokens: usize, extra: Value, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, Usage)>
```

## Source

```
    fn answer(&self, messages: &[(&str, String)], temperature: f32, max_tokens: usize, extra: Value, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, Usage)> {
        let mut body = json!({ "messages": messages.iter().map(|(r, c)| json!({ "role": r, "content": c })).collect::<Vec<_>>(),
            "temperature": temperature, "max_tokens": max_tokens, "seed": 7, "stream": true, "cache_prompt": true });
        for (k, v) in extra.as_object().into_iter().flatten() { body[k] = v.clone(); }
        let start = Instant::now();
        let res = self.agent.post(&format!("http://127.0.0.1:{}/v1/chat/completions", self.port))
            .set("Authorization", &format!("Bearer {}", self.key)).set("Content-Type", "application/json").send_string(&body.to_string())
            .map_err(|e| match e { ureq::Error::Status(c, r) => anyhow!("the model refused the request ({c}): {}", r.into_string().unwrap_or_default()), e => anyhow!("the model server is not answering: {e}") })?;
        let (mut out, mut tokens) = (String::new(), 0);
        for line in BufReader::new(res.into_reader()).lines() {
            if cancel.load(Ordering::Relaxed) { bail!("stopped"); }
            let line = line.context("the model stopped in the middle of an answer")?;
            let Some(data) = line.strip_prefix("data: ") else { continue };
            if data == "[DONE]" { break; }
            if let Some(t) = piece(data)? { tokens += 1; out.push_str(&t); on(&t); }
        }
        Ok((out, Usage { tokens, seconds: start.elapsed().as_secs_f64() }))
    }
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)

[engine/src/model.rs, lines 121 to 138](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L121-L138)

## See also

- [engine/src/model.rs](../source/engine-model.md)
