# is_code in engine/src/lang.rs

[Documentation](../README.md) · Source reference

A programming language, as opposed to data, markup or prose.

## Signature

```
pub fn is_code(self) -> bool
```

## Source

```
    pub fn is_code(self) -> bool {
        !matches!(self, Html | Css | Json | Yaml | Toml | Markdown | Text)
    }
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/lang.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/lang.rs, lines 69 to 71](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L69-L71)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
