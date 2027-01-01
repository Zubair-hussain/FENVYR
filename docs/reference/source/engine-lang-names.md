# names in engine/src/lang.rs

[Documentation](../README.md) · Source reference

The code with letters of every language left in, for finding names. Lines stay the same.

## Signature

```
pub fn names(&self, src: &[u8]) -> String
```

## Source

```
    pub fn names(&self, src: &[u8]) -> String {
        let out: Vec<u8> = src.iter().zip(&self.kinds).map(|(&b, k)| if b == b'\n' || *k == Kind::Code { b } else { b' ' }).collect();
        String::from_utf8_lossy(&out).replace('\u{feff}', " ")
    }
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/lang.rs, lines 91 to 94](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L91-L94)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
