# start in engine/src/model.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn start(file: &ModelFile, progress: &dyn Fn(&str)) -> Result<Model>
```

## Source

```
    pub fn start(file: &ModelFile, progress: &dyn Fn(&str)) -> Result<Model> {
        let exe = which("llama-server").with_context(|| format!("llama-server is missing. Run {} once (see docs/INSTALL.md)", crate::proc::SETUP))?;
        let gpu = std::env::var("FENVYR_GPU_LAYERS").unwrap_or_else(|_| "99".into());
        progress(&format!("loading {}", file.name));
        match Self::launch(&exe, file, &gpu) {
            Ok(m) => Ok(m),
            // A graphics card that is too small or has an old driver fails here.
            Err(_) if gpu != "0" => { progress("the graphics card could not load it, using the processor"); Self::launch(&exe, file, "0") }
            Err(e) => Err(e),
        }
    }
```

## Called from

- [engine/src/audit.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[engine/src/model.rs, lines 42 to 52](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L42-L52)

## See also

- [engine/src/model.rs](../source/engine-model.md)
