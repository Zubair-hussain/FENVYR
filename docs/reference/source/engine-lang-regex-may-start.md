# regex_may_start in engine/src/lang.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn regex_may_start(src: &[u8], i: usize) -> bool
```

## Source

```
fn regex_may_start(src: &[u8], i: usize) -> bool {
    let Some(p) = src[..i].iter().rposition(|b| !b.is_ascii_whitespace()) else { return true };
    if b"(,=:[!&|?;+-*%~^".contains(&src[p]) { return true; }
    if !src[p].is_ascii_alphabetic() { return false; }
    let s = src[..=p].iter().rposition(|b| !b.is_ascii_alphanumeric() && *b != b'_').map_or(0, |q| q + 1);
    matches!(&src[s..=p], b"return" | b"typeof" | b"case" | b"in" | b"of" | b"delete" | b"void")
}
```

## Called from

- [engine/src/lang.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs)

[engine/src/lang.rs, lines 261 to 267](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L261-L267)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
