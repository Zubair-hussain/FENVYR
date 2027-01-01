# code in engine/src/lang.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn code(s: &str, l: Lang) -> String
```

## Source

```
    fn code(s: &str, l: Lang) -> String { lex(s.as_bytes(), l).mask(s.as_bytes(), &[Kind::Code]) }
```

[engine/src/lang.rs, lines 318 to 318](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L318-L318)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
