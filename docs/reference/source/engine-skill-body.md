# body in engine/src/skill.rs

[Documentation](../README.md) · Source reference

The text below the header between two lines of dashes.

## Signature

```
fn body(text: &str) -> String
```

## Source

```
fn body(text: &str) -> String {
    let t = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let rest = t.strip_prefix("---\n").and_then(|r| r.find("\n---").map(|i| r[i + 4..].split_once('\n').map_or("", |x| x.1)));
    rest.unwrap_or(&t).trim().to_string()
}
```

[engine/src/skill.rs, lines 100 to 104](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs#L100-L104)

## See also

- [engine/src/skill.rs](../source/engine-skill.md)
