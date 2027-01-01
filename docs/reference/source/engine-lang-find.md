# find in engine/src/lang.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn find(src: &[u8], pat: &[u8], from: usize) -> Option<usize>
```

## Source

```
fn find(src: &[u8], pat: &[u8], from: usize) -> Option<usize> {
    src.get(from..)?.windows(pat.len()).position(|w| w == pat).map(|p| p + from)
}
```

[engine/src/lang.rs, lines 288 to 290](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L288-L290)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
