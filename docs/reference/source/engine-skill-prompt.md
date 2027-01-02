# prompt in engine/src/skill.rs

[Documentation](../README.md) · Source reference

What the model is told: the skill, then the request. Says whether the skill was cut.

## Signature

```
pub fn prompt(body: &str, text: &str, room: usize) -> (String, bool)
```

## Source

```
pub fn prompt(body: &str, text: &str, room: usize) -> (String, bool) {
    let short: String = body.chars().take(room).collect();
    let cut = short.len() < body.len();
    let asked = if text.is_empty() { "Begin. If you need something from me first, ask for it." } else { text };
    (format!("<skill>\n{}\n</skill>\n\nFollow the skill above for this request:\n{asked}", short.replace("$ARGUMENTS", text)), cut)
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [engine/src/skill.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs)

[engine/src/skill.rs, lines 107 to 112](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs#L107-L112)

## See also

- [engine/src/skill.rs](../source/engine-skill.md)
