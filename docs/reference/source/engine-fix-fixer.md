# fixer in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn fixer<'a>(root: &'a Path, ix: &'a Index, stop: &'a AtomicBool) -> Fixer<'a>
```

## Source

```
    fn fixer<'a>(root: &'a Path, ix: &'a Index, stop: &'a AtomicBool) -> Fixer<'a> { Fixer { root, ix, model: None, trusted: false, cancel: stop, progress: &|_| {}, methods: vec![] } }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 471 to 471](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L471-L471)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
