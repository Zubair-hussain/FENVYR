# shape_in in engine/src/create.rs

[Documentation](../README.md) · Source reference

The shape at the end of a wish: &quot;a lighthouse, tall&quot; or &quot;a cat, 4k, square&quot;.

## Signature

```
pub fn shape_in(text: &str) -> &'static str
```

## Source

```
pub fn shape_in(text: &str) -> &'static str {
    static SHAPE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i),\s*(wide|tall|square)\s*(?:,\s*4k\s*)?$").unwrap());
    SHAPE.captures(text).map_or("", |m| match m[1].to_lowercase().as_str() { "tall" => "tall", "square" => "square", _ => "wide" })
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/create.rs, lines 65 to 68](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L65-L68)

## See also

- [engine/src/create.rs](../source/engine-create.md)
