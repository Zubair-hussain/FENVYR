# start in engine/src/model.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn start(file: &ModelFile, progress: &dyn Fn(&str)) -> Result<Model>
```

## Source

```
    pub fn start(file: &ModelFile, progress: &dyn Fn(&str)) -> Result<Model> { Ok(Model { name: file.name.clone(), at: At::Here(Server::start(file, progress)?) }) }
```

## Called from

- [engine/src/audit.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)
- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/main.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/main.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [engine/src/watchdog/limits.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs)
- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[engine/src/model.rs, lines 51 to 51](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L51-L51)

## See also

- [engine/src/model.rs](../source/engine-model.md)
