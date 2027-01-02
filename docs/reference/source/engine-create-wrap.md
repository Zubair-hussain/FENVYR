# wrap in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn wrap(s: &str, width: usize) -> String
```

## Source

```
fn wrap(s: &str, width: usize) -> String {
    let (mut out, mut n) = (String::new(), 0);
    for w in s.split_whitespace() {
        let l = w.chars().count();
        if n > 0 && n + 1 + l > width { out.push('\n'); n = 0; } else if n > 0 { out.push(' '); n += 1; }
        out += w;
        n += l;
    }
    out
}
```

[engine/src/create.rs, lines 290 to 299](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L290-L299)

## See also

- [engine/src/create.rs](../source/engine-create.md)
