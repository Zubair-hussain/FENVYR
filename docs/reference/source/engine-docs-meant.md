# meant in engine/src/docs.rs

[Documentation](../README.md) · Source reference

The language a question is about: its own words win over the open file.

## Signature

```
fn meant<'a>(terms: &[String], lang: Option<&'a str>) -> Option<&'a str>
```

## Source

```
fn meant<'a>(terms: &[String], lang: Option<&'a str>) -> Option<&'a str> {
    terms.iter().find_map(|t| Some(match t.as_str() {
        "python" => "python", "rust" => "rust", "go" | "golang" => "go", "java" => "java", "javascript" | "js" => "javascript",
        "typescript" | "ts" => "typescript", "cpp" => "cpp", "react" => "react", "css" => "css", "html" => "html", "node" | "nodejs" => "nodejs", _ => return None,
    })).or(lang.map(|l| match l { "c" => "cpp", "jsx" | "tsx" => "react", l => l }))
}
```

## Called from

- [engine/src/docs.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)

[engine/src/docs.rs, lines 109 to 114](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L109-L114)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
