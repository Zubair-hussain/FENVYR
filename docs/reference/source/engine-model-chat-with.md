# chat_with in engine/src/model.rs

[Documentation](../README.md) · Source reference

`extra` adds request settings, such as a JSON schema the answer must follow.

## Signature

```
pub fn chat_with(&self, messages: &[(&str, String)], temperature: f32, max_tokens: usize, extra: Value, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, Usage)>
```

## Source

```
    pub fn chat_with(&self, messages: &[(&str, String)], temperature: f32, max_tokens: usize, extra: Value, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, Usage)> {
        let s = match &self.at { At::Here(s) => s, At::Cloud(a) => return a.chat(&self.name, messages, temperature, max_tokens, &extra, cancel, on) };
        let _work = s.guard.work();
        let r = s.answer(messages, temperature, max_tokens, extra, cancel, on);
        match s.guard.stopped() { Some(why) => bail!("{why}"), None => r }
    }
```

## Called from

- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/model.rs, lines 65 to 70](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L65-L70)

## See also

- [engine/src/model.rs](../source/engine-model.md)
