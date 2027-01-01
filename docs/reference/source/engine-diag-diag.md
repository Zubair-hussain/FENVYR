# diag in engine/src/diag.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn diag(file: &str, line: u32, col: u32, severity: &str, message: impl Into<String>, source: &str) -> Diagnostic
```

## Source

```
fn diag(file: &str, line: u32, col: u32, severity: &str, message: impl Into<String>, source: &str) -> Diagnostic {
    Diagnostic { file: file.into(), line, col, severity: severity.into(), code: String::new(), message: message.into(), source: source.into(), help: String::new(), edits: vec![], text: String::new() }
}
```

[engine/src/diag.rs, lines 187 to 189](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L187-L189)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
