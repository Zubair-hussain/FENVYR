# kit in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn kit() -> Result<Kit>
```

## Source

```
pub fn kit() -> Result<Kit> {
    let missing = format!("pictures are not set up yet. Run {} {} once (5.3 GB)", crate::proc::SETUP, if cfg!(windows) { "-Create" } else { "--create" });
    let missing = || missing.clone();
    let m = app_dir().join("models");
    let exe = app_dir().join("runtime-image").join(if cfg!(windows) { "sd-cli.exe" } else { "sd-cli" });
    Ok(Kit {
        exe: if exe.is_file() { exe } else { which("sd-cli").with_context(missing)? },
        draw: first(&m.join("image"), |n| n.contains("klein") && n.ends_with(".gguf")).with_context(missing)?,
        vae: first(&m.join("image"), |n| n.contains("vae")).with_context(missing)?,
        text: first(&m, |n| n.contains("qwen3-4b") && n.ends_with(".gguf")).with_context(missing)?,
    })
}
```

[engine/src/create.rs, lines 29 to 40](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L29-L40)

## See also

- [engine/src/create.rs](../source/engine-create.md)
