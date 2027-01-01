# enclosing in engine/src/index.rs

[Documentation](../README.md) · Source reference

The symbol whose body most likely contains this line.

## Signature

```
pub fn enclosing(&self, path: &str, line: u32) -> Option<&Symbol>
```

## Source

```
    pub fn enclosing(&self, path: &str, line: u32) -> Option<&Symbol> {
        let f = self.files.binary_search_by(|r| r.path.as_str().cmp(path)).ok()? as u32;
        let i = self.symbols.partition_point(|s| (s.file, s.line) <= (f, line));
        i.checked_sub(1).map(|i| &self.symbols[i]).filter(|s| s.file == f)
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/index.rs, lines 412 to 416](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L412-L416)

## See also

- [engine/src/index.rs](../source/engine-index.md)
