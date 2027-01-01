# is_test in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn is_test(file: &str, line: &str) -> bool
```

## Source

```
fn is_test(file: &str, line: &str) -> bool {
    let f = file.to_lowercase();
    f.split('/').any(|p| p == "tests" || p == "test" || p == "__tests__") || f.contains("_test.") || f.contains(".test.") || f.contains(".spec.") || f.rsplit('/').next().is_some_and(|n| n.starts_with("test")) || line.contains("assert")
}
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 273 to 276](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L273-L276)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
