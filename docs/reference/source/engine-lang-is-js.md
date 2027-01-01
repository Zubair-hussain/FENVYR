# is_js in engine/src/lang.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn is_js(self) -> bool
```

## Source

```
    pub fn is_js(self) -> bool {
        matches!(self, JavaScript | Jsx | TypeScript | Tsx)
    }
```

## Called from

- [engine/src/lang.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs)

[engine/src/lang.rs, lines 64 to 66](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L64-L66)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
