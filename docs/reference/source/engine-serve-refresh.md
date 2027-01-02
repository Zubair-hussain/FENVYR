# refresh in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn refresh(&mut self, emit: Emit) -> Result<()>
```

## Source

```
    fn refresh(&mut self, emit: Emit) -> Result<()> {
        let (ix, st) = Index::refresh(&self.root, self.ix.take(), &|d, t| if d > 0 { emit("progress", json!(format!("reading {d} of {t} files"))) })?;
        self.ix = Some(ix);
        self.stats = Some(st);
        Ok(())
    }
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 37 to 42](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L37-L42)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
