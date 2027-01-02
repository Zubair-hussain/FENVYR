# chat in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn chat(&self, model: &str, messages: &[(&str, String)], temperature: f32, max_tokens: usize, extra: &Value, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, Usage)>
```

## Source

```
    pub fn chat(&self, model: &str, messages: &[(&str, String)], temperature: f32, max_tokens: usize, extra: &Value, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, Usage)> {
        let name = MODELS.iter().map(|m| m.0).find(|m| *m == model).context("there is no such cloud model")?;
        let mut hidden = Hidden::default();
        // What is only true for a model on this computer is left out.
        let messages: Vec<Value> = messages.iter().map(|(r, c)| {
            let c = if *r == "system" { c.replace(" that runs entirely on the user's own computer, without the internet", "").replace(" that runs on the user's own computer", "") } else { hidden.cover(c) };
            json!({ "role": r, "content": c })
        }).collect();
        let mut body = json!({ "model": name, "messages": messages, "temperature": temperature, "max_tokens": max_tokens });
        if !extra["response_format"].is_null() { body["response_format"] = extra["response_format"].clone(); }
        let body = body.to_string();
        let start = Instant::now();
        for wait in [3, 6, 12, 0] {
            watchdog::sent(name, body.len(), hidden.0.len());
            match self.reach(|way| self.answer(way, &body, &hidden, cancel, on)) {
                // Too many questions at once: a repair asks several in a row.
                Err(Failed::Busy(_)) if wait > 0 => for _ in 0..wait * 5 { if cancel.load(Relaxed) { bail!("stopped"); } std::thread::sleep(Duration::from_millis(200)); },
                Err(e) => return Err(e.into()),
                Ok((text, tokens)) => return Ok((text, Usage { tokens, seconds: start.elapsed().as_secs_f64() })),
            }
        }
        unreachable!("the last try always returns")
    }
```

[engine/src/cloud.rs, lines 136 to 158](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L136-L158)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
