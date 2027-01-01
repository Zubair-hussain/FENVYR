# load_model in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn load_model(&mut self, p: &Value, emit: Emit) -> Result<()>
```

## Source

```
    fn load_model(&mut self, p: &Value, emit: Emit) -> Result<()> { self.load_for(p, true, emit) }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 43 to 43](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L43-L43)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
