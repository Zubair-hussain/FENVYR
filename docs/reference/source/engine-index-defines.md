# defines in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn defines(&self, file: u32, line: u32) -> bool
```

## Source

```
    fn defines(&self, file: u32, line: u32) -> bool {
        let i = self.symbols.partition_point(|s| (s.file, s.line) < (file, line));
        self.symbols.get(i).is_some_and(|s| s.file == file && s.line == line)
    }
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/index.rs, lines 361 to 364](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L361-L364)

## See also

- [engine/src/index.rs](../source/engine-index.md)
