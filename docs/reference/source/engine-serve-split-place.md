# split_place in engine/src/serve.rs

[Documentation](../README.md) · Source reference

Reads FILE:LINE, and FILE:LINE:COLUMN as the list of errors prints it.

## Signature

```
fn split_place(s: &str) -> Option<(String, u32)>
```

## Source

```
fn split_place(s: &str) -> Option<(String, u32)> {
    let (f, l) = s.trim().rsplit_once(':')?;
    let l: u32 = l.parse().ok()?;
    let (f, l) = f.rsplit_once(':').and_then(|(f, n)| Some((f, n.parse().ok()?))).unwrap_or((f, l));
    Some((f.replace('\\', "/").trim_start_matches("./").to_string(), l))
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 498 to 503](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L498-L503)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
