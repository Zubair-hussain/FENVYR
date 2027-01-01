# brackets_must_balance in engine/src/lang.rs

[Documentation](../README.md) · Source reference

Languages where every bracket in code must be closed. JSX text, shell `case x)` and PHP&#x27;s embedded HTML would all give false alarms.

## Signature

```
pub fn brackets_must_balance(self) -> bool
```

## Source

```
    pub fn brackets_must_balance(self) -> bool {
        matches!(self, C | Cpp | Rust | Go | JavaScript | TypeScript | Python | Java | CSharp | Kotlin)
    }
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)

[engine/src/lang.rs, lines 75 to 77](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L75-L77)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
