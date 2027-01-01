# regex_end in engine/src/lang.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn regex_end(src: &[u8], i: usize) -> Option<usize>
```

## Source

```
fn regex_end(src: &[u8], i: usize) -> Option<usize> {
    let (mut j, mut class) = (i + 1, false);
    while j < src.len() {
        match src[j] {
            b'\\' => j += 1,
            b'\n' => return None,
            b'[' => class = true,
            b']' => class = false,
            b'/' if !class => return Some(j + 1),
            _ => {}
        }
        j += 1;
    }
    None
}
```

## Called from

- [engine/src/lang.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs)

[engine/src/lang.rs, lines 269 to 283](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L269-L283)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
