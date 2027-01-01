# line_of in engine/src/lang.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn line_of(src: &[u8], at: usize) -> usize
```

## Source

```
pub fn line_of(src: &[u8], at: usize) -> usize {
    src[..at.min(src.len())].iter().filter(|&&b| b == b'\n').count() + 1
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/lang.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs)

[engine/src/lang.rs, lines 311 to 313](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L311-L313)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
