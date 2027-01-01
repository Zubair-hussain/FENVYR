# failure in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn failure(&self, output: &str) -> Failure
```

## Source

```
    pub fn failure(&self, output: &str) -> Failure {
        Failure { error: error_line(output), places: trace(self.root, self.ix, output).into_iter().filter(|f| f.in_project).map(|f| f.text).collect() }
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/fix.rs, lines 245 to 247](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L245-L247)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
