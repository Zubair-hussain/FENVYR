# words in engine/src/index.rs

[Documentation](../README.md) · Source reference

Calls `f` with every identifier-like word, lowercased, plus the parts of compound names: `parseHttpHeader` also yields `parse`, `http`, `header`.

## Signature

```
pub fn words(src: &[u8], parts: bool, mut f: impl FnMut(&str)) -> bool
```

## Source

```
pub fn words(src: &[u8], parts: bool, mut f: impl FnMut(&str)) -> bool {
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let (mut i, mut long, mut buf) = (0, false, String::new());
    while i < src.len() {
        if !is_word(src[i]) { i += 1; continue; }
        let s = i;
        while i < src.len() && is_word(src[i]) { i += 1; }
        let w = &src[s..i];
        if w.len() > MAX_TERM { long = true; continue; }
        if w.len() < 2 { continue; }
        buf.clear();
        buf.extend(w.iter().map(|b| b.to_ascii_lowercase() as char));
        f(&buf);
        if !parts { continue; }
        let mut p = 0;
        for j in 1..=w.len() {
            let cut = j == w.len() || w[j] == b'_' || w[j - 1] == b'_' || (w[j].is_ascii_uppercase() && w[j - 1].is_ascii_lowercase());
            if cut {
                if j - p >= 3 && j - p < w.len() && w[p] != b'_' { f(&buf[p..j]); }
                p = j;
            }
        }
    }
    long
}
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/index.rs, lines 90 to 114](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L90-L114)

## See also

- [engine/src/index.rs](../source/engine-index.md)
