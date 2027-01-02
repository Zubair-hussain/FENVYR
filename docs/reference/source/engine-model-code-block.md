# code_block in engine/src/model.rs

[Documentation](../README.md) · Source reference

The code from a reply: the first fenced block, or everything if unfenced.

## Signature

```
pub fn code_block(reply: &str) -> Option<String>
```

## Source

````
pub fn code_block(reply: &str) -> Option<String> {
    let Some(a) = reply.find("```") else { return (!reply.trim().is_empty()).then(|| reply.trim_end().to_string()) };
    let body = &reply[a + 3..];
    let body = &body[body.find('\n')? + 1..];
    Some(body[..body.find("\n```").or_else(|| body.find("```"))?].to_string())
}
````

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)

[engine/src/model.rs, lines 169 to 174](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L169-L174)

## See also

- [engine/src/model.rs](../source/engine-model.md)
