# put in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn put(out: &mut Vec<u8>, mut v: u32)
```

## Source

```
fn put(out: &mut Vec<u8>, mut v: u32) { while v >= 128 { out.push(v as u8 | 128); v >>= 7; } out.push(v as u8); }
```

[engine/src/index.rs, lines 116 to 116](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L116-L116)

## See also

- [engine/src/index.rs](../source/engine-index.md)
