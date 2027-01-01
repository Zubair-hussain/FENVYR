# for_line in engine/src/docs.rs

[Documentation](../README.md) · Source reference

For one line of code: a word such as `css` in it is no question about CSS.

## Signature

```
pub fn for_line(line: &str, lang: Option<&str>) -> Vec<Doc>
```

## Source

```
pub fn for_line(line: &str, lang: Option<&str>) -> Vec<Doc> { find(line, lang, false) }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/docs.rs, lines 51 to 51](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L51-L51)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
