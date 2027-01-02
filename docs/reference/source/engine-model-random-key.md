# random_key in engine/src/model.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn random_key() -> String
```

## Source

```
fn random_key() -> String {
    // RandomState is seeded by the operating system's random source.
    use std::hash::{BuildHasher, Hasher};
    (0..4).map(|i| { let mut h = std::collections::hash_map::RandomState::new().build_hasher(); h.write_u32(i); format!("{:016x}", h.finish()) }).collect()
}
```

## Called from

- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)

[engine/src/model.rs, lines 162 to 166](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L162-L166)

## See also

- [engine/src/model.rs](../source/engine-model.md)
