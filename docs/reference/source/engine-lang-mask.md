# mask in engine/src/lang.rs

[Documentation](../README.md) · Source reference

Source with everything except the wanted kinds blanked out. Offsets and line numbers stay identical to the original file.

## Signature

```
pub fn mask(&self, src: &[u8], keep: &[Kind]) -> String
```

## Source

```
    pub fn mask(&self, src: &[u8], keep: &[Kind]) -> String {
        let out: Vec<u8> = src.iter().zip(&self.kinds)
            .map(|(&b, k)| if b == b'\n' || (keep.contains(k) && b < 128) { b } else { b' ' })
            .collect();
        // Only ASCII bytes are ever emitted, so this cannot fail.
        String::from_utf8(out).unwrap_or_default()
    }
```

[engine/src/lang.rs, lines 98 to 104](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L98-L104)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
