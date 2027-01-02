# chat in engine/src/model.rs

[Documentation](../README.md) · Source reference

Sends a chat and calls `on` with each piece of text as it arrives.

## Signature

```
pub fn chat(&self, messages: &[(&str, String)], temperature: f32, max_tokens: usize, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, Usage)>
```

## Source

```
    pub fn chat(&self, messages: &[(&str, String)], temperature: f32, max_tokens: usize, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, Usage)> {
        self.chat_with(messages, temperature, max_tokens, json!({}), cancel, on)
    }
```

[engine/src/model.rs, lines 60 to 62](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L60-L62)

## See also

- [engine/src/model.rs](../source/engine-model.md)
