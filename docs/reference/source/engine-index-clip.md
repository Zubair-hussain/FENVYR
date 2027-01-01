# clip in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn clip(l: &str) -> String
```

## Source

```
pub fn clip(l: &str) -> String {
    let t = l.trim();
    if t.chars().count() <= 200 { t.to_string() } else { t.chars().take(200).chain("…".chars()).collect() }
}
```

[engine/src/index.rs, lines 425 to 428](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L425-L428)

## See also

- [engine/src/index.rs](../source/engine-index.md)
