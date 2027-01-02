# names_a_file in engine/src/serve.rs

[Documentation](../README.md) · Source reference

One word with an ending, such as notes.md, is meant as a file and not as a text.

## Signature

```
fn names_a_file(s: &str) -> bool
```

## Source

```
fn names_a_file(s: &str) -> bool {
    !s.contains(char::is_whitespace) && s.rsplit_once('.').is_some_and(|(a, e)| !a.is_empty() && (1..=5).contains(&e.len()) && e.chars().all(|c| c.is_ascii_alphanumeric()))
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 548 to 550](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L548-L550)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
