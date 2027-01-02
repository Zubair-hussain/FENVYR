# scan in engine/src/audit.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn scan(src: &str, lang: Lang, path: &str) -> (Vec<Finding>, usize)
```

## Source

```
    fn scan(src: &str, lang: Lang, path: &str) -> (Vec<Finding>, usize) {
        static C: std::sync::LazyLock<Vec<Compiled>> = std::sync::LazyLock::new(|| compile(&rules()).unwrap());
        super::scan(&C, src, lang, path)
    }
```

[engine/src/audit.rs, lines 159 to 162](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs#L159-L162)

## See also

- [engine/src/audit.rs](../source/engine-audit.md)
