# bracket_error in engine/src/lang.rs

[Documentation](../README.md) · Source reference

First bracket problem in the file: (byte offset, message).

## Signature

```
pub fn bracket_error(src: &[u8], lexed: &Lexed) -> Option<(usize, String)>
```

## Source

```
pub fn bracket_error(src: &[u8], lexed: &Lexed) -> Option<(usize, String)> {
    let mut stack: Vec<(u8, usize)> = Vec::new();
    for (i, &b) in src.iter().enumerate() {
        if lexed.kinds[i] != Kind::Code { continue; }
        let open = match b {
            b'(' | b'[' | b'{' => { stack.push((b, i)); continue; }
            b')' => b'(', b']' => b'[', b'}' => b'{',
            _ => continue,
        };
        match stack.pop() {
            Some((o, _)) if o == open => {}
            Some((o, at)) => return Some((i, format!("`{}` closes `{}` opened on line {}", b as char, o as char, line_of(src, at)))),
            None => return Some((i, format!("`{}` has no matching opening bracket", b as char))),
        }
    }
    stack.pop().map(|(o, at)| (at, format!("`{}` is never closed", o as char)))
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/lang.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs)

[engine/src/lang.rs, lines 293 to 309](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L293-L309)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
