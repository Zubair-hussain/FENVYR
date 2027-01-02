# usable in engine/src/model.rs

[Documentation](../README.md) · Source reference

False after the watchdog ended it.

## Signature

```
pub fn usable(&self) -> bool
```

## Source

```
    pub fn usable(&self) -> bool { match &self.at { At::Here(s) => s.guard.stopped().is_none(), At::Cloud(_) => true } }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/model.rs, lines 49 to 49](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L49-L49)

## See also

- [engine/src/model.rs](../source/engine-model.md)
