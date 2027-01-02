# which in engine/src/proc.rs

[Documentation](../README.md) · Source reference

Looks on PATH, then in the default install folders of the Rust and Go toolchains, which are often installed without being added to PATH.

## Signature

```
pub fn which(tool: &str) -> Option<PathBuf>
```

## Source

```
pub fn which(tool: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) { format!("{tool}.exe") } else { tool.to_string() };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if let Some(h) = home() {
        dirs.push(h.join(".cargo/bin"));
        if let Ok(rd) = std::fs::read_dir(h.join("sdk")) { dirs.extend(rd.flatten().map(|e| e.path().join("bin"))); }
    }
    dirs.push(app_dir().join("runtime"));
    dirs.push("C:/Program Files/Go/bin".into());
    // A program started from the Mac desktop does not get the PATH of the terminal.
    dirs.extend(["/usr/local/go/bin", "/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    // Relative PATH entries are skipped: they would resolve inside the project
    // being checked, which could then supply its own "node.exe".
    dirs.into_iter().filter(|d| d.is_absolute()).map(|d| d.join(&exe)).find(|p| p.is_file())
}
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/docs.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [engine/src/skill.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs)
- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/proc.rs, lines 14 to 28](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs#L14-L28)

## See also

- [engine/src/proc.rs](../source/engine-proc.md)
