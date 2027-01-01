# key in engine/src/diag.rs

[Documentation](../README.md) · Source reference

Identity that survives lines moving around it.

## Signature

```
pub fn key(&self) -> (String, String, String)
```

## Source

```
    pub fn key(&self) -> (String, String, String) { (self.file.clone(), self.code.clone(), self.message.clone()) }
```

[engine/src/diag.rs, lines 42 to 42](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L42-L42)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
