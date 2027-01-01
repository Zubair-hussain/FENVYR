# hash in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn hash(b: &[u8]) -> u64
```

## Source

```
fn hash(b: &[u8]) -> u64 { b.iter().fold(0xcbf29ce484222325, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001b3)) }
```

[engine/src/fix.rs, lines 413 to 413](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L413-L413)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
