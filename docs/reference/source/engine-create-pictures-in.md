# pictures_in in engine/src/create.rs

[Documentation](../README.md) · Source reference

`the way home --pictures a.png,b.png` is a text and a list.

## Signature

```
pub fn pictures_in(text: &str) -> (&str, Option<&str>)
```

## Source

```
pub fn pictures_in(text: &str) -> (&str, Option<&str>) {
    match text.split_once("--pictures") {
        Some((t, list)) if !list.trim().is_empty() => (if t.trim().is_empty() { "my video" } else { t.trim() }, Some(list.trim())),
        _ => (text, None),
    }
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/create.rs, lines 195 to 200](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L195-L200)

## See also

- [engine/src/create.rs](../source/engine-create.md)
