# get in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn get(b: &[u8], i: &mut usize) -> Option<u32>
```

## Source

```
fn get(b: &[u8], i: &mut usize) -> Option<u32> {
    let (mut v, mut s) = (0u32, 0);
    loop { let x = *b.get(*i)?; *i += 1; v |= ((x & 127) as u32).checked_shl(s)?; if x < 128 { return Some(v); } s += 7; }
}
```

[engine/src/index.rs, lines 117 to 120](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L117-L120)

## See also

- [engine/src/index.rs](../source/engine-index.md)
