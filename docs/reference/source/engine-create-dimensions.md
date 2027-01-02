# dimensions in engine/src/create.rs

[Documentation](../README.md) · Source reference

Width and height, from the first bytes of a PNG or JPEG.

## Signature

```
pub fn dimensions(p: &Path) -> Result<(u32, u32)>
```

## Source

```
pub fn dimensions(p: &Path) -> Result<(u32, u32)> {
    let mut b = vec![];
    std::fs::File::open(p).with_context(|| format!("cannot open {}", p.display()))?.take(1 << 20).read_to_end(&mut b)?;
    let be = |i: usize, n: usize| b.get(i..i + n).map(|s| s.iter().fold(0u32, |a, x| a << 8 | *x as u32));
    let got = if b.starts_with(b"\x89PNG") { be(16, 4).zip(be(20, 4)) } else if b.starts_with(&[0xff, 0xd8]) {
        let mut i = 2;
        loop {
            let (Some(m), Some(n)) = (be(i, 2), be(i + 2, 2)) else { break None };
            if matches!(m, 0xffc0..=0xffcf) && !matches!(m, 0xffc4 | 0xffc8 | 0xffcc) { break be(i + 7, 2).zip(be(i + 5, 2)); }
            if m & 0xff00 != 0xff00 || n < 2 { break None; }
            i += 2 + n as usize;
        }
    } else { None };
    got.filter(|(w, h)| *w > 0 && *h > 0).with_context(|| format!("{} is not a PNG or JPEG picture", p.display()))
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/create.rs, lines 71 to 85](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L71-L85)

## See also

- [engine/src/create.rs](../source/engine-create.md)
