# memchr in engine/src/lang.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn memchr(b: u8, src: &[u8], from: usize) -> Option<usize>
```

## Source

```
fn memchr(b: u8, src: &[u8], from: usize) -> Option<usize> {
    src.get(from..)?.iter().position(|&x| x == b).map(|p| p + from)
}
```

## Called from

- [engine/src/lang.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs)

[engine/src/lang.rs, lines 285 to 287](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L285-L287)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
