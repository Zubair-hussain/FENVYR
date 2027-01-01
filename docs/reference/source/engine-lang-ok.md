# ok in engine/src/lang.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn ok(s: &str, l: Lang)
```

## Source

```
    fn ok(s: &str, l: Lang) {
        let x = lex(s.as_bytes(), l);
        assert_eq!(x.unterminated, None, "{s}");
        assert_eq!(bracket_error(s.as_bytes(), &x), None, "{s}");
    }
```

[engine/src/lang.rs, lines 319 to 323](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L319-L323)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
