# made in engine/src/plugin.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn made(json: &str, rules: &str) -> Result<Plugin>
```

## Source

```
    fn made(json: &str, rules: &str) -> Result<Plugin> {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("plugin.json"), json).unwrap();
        std::fs::write(d.path().join("rules.json"), rules).unwrap();
        read(d.path())
    }
```

[engine/src/plugin.rs, lines 132 to 137](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs#L132-L137)

## See also

- [engine/src/plugin.rs](../source/engine-plugin.md)
