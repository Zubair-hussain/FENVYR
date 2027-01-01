# related in engine/src/docs.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn related(a: &str, b: &str) -> bool
```

## Source

```
fn related(a: &str, b: &str) -> bool {
    let family = |l: &str| match l { "c" | "cpp" => 1, "javascript" | "jsx" | "typescript" | "tsx" | "react" => 2, "rust" => 3, "go" => 4, "python" => 5, "java" => 6, _ => 0 };
    a == b || (family(a) != 0 && family(a) == family(b))
}
```

## Called from

- [engine/src/docs.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)

[engine/src/docs.rs, lines 26 to 29](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L26-L29)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
