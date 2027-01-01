# same in engine/src/docs.rs

[Documentation](../README.md) · Source reference

Manuals often use another word than people do.

## Signature

```
fn same(term: &str) -> &'static [&'static str]
```

## Source

```
fn same(term: &str) -> &'static [&'static str] {
    match term { "vec" => &["vector"], "loop" => &["statement", "expression", "iteration", "while", "for"], "dictionary" | "dict" => &["dict", "dictionary"], "list" => &["array"], "array" => &["list", "slice"], "string" => &["str", "text"],
        "function" => &["fn", "func", "def"], "error" => &["exception", "panic"], "exception" => &["error"], "conditional" => &["if"], "file" => &["path", "fs"], "read" | "open" => &["reading", "open"], "write" => &["writing"], "thread" => &["concurrency", "goroutine"], _ => &[] }
}
```

[engine/src/docs.rs, lines 123 to 126](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L123-L126)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
