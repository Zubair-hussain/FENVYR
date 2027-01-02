# fit in engine/src/create.rs

[Documentation](../README.md) · Source reference

The closest size of about one megapixel with the same shape.

## Signature

```
fn fit(w: u32, h: u32) -> (u32, u32)
```

## Source

```
fn fit(w: u32, h: u32) -> (u32, u32) {
    let k = (921_600.0 / (w as f64 * h as f64)).sqrt();
    let r = |x: u32| (((x as f64 * k) / 16.0).round() as u32 * 16).clamp(256, 2048);
    (r(w), r(h))
}
```

[engine/src/create.rs, lines 88 to 92](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L88-L92)

## See also

- [engine/src/create.rs](../source/engine-create.md)
