# beside_code in engine/src/docs.rs

[Documentation](../README.md) · Source reference

The same for a question about the user&#x27;s own code. &quot;What does the light function do?&quot; is not about CSS, so the manuals are read only if a short question names a language.

## Signature

```
pub fn beside_code(query: &str, lang: Option<&str>) -> Vec<Doc>
```

## Source

```
pub fn beside_code(query: &str, lang: Option<&str>) -> Vec<Doc> { find(query, lang, names_a_language(query)) }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/docs.rs, lines 48 to 48](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L48-L48)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
