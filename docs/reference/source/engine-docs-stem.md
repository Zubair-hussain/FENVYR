# stem in engine/src/docs.rs

[Documentation](../README.md) · Source reference

&quot;loops&quot; and &quot;loop&quot; are the same word here, and so are &quot;dictionaries&quot; and &quot;dictionary&quot;.

## Signature

```
fn stem(w: &str) -> String
```

## Source

```
fn stem(w: &str) -> String {
    if let Some(y) = w.strip_suffix("ies").filter(|y| y.len() > 2) { return format!("{y}y"); }
    if w.len() > 3 && !w.ends_with("ss") { w.strip_suffix('s').unwrap_or(w).into() } else { w.into() }
}
```

[engine/src/docs.rs, lines 117 to 120](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L117-L120)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
