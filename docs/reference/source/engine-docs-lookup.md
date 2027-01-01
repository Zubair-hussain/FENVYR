# lookup in engine/src/docs.rs

[Documentation](../README.md) · Source reference

Everything known about an error or a name such as `E0382` or `fmt.Println`.

## Signature

```
pub fn lookup(query: &str, lang: Option<&str>) -> Vec<Doc>
```

## Source

```
pub fn lookup(query: &str, lang: Option<&str>) -> Vec<Doc> { find(query, lang, true) }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/docs.rs, lines 44 to 44](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L44-L44)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
