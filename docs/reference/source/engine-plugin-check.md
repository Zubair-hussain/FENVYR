# check in engine/src/plugin.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn check(m: &Manifest) -> Result<()>
```

## Source

```
fn check(m: &Manifest) -> Result<()> {
    let good = |s: &str| s.len() <= 32 && s.starts_with(|c: char| c.is_ascii_lowercase()) && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !good(&m.name) { bail!("\"name\" must be small letters, digits and dashes, such as my-rules"); }
    if !good(&m.command) { bail!("\"command\" must be small letters, digits and dashes, such as my-rules"); }
    if TAKEN.contains(&m.command.as_str()) { bail!("the command /{} already belongs to Fenvyr. Choose another", m.command); }
    if !matches!(m.model.as_str(), "" | "code" | "words") { bail!("\"model\" must be code or words"); }
    match m.kind.as_str() {
        "audit" if m.rules.is_empty() => bail!("an audit plugin needs \"rules\", the name of its rules file"),
        "prompt" if m.prompt.is_empty() => bail!("a prompt plugin needs \"prompt\""),
        "run" if m.run.is_empty() => bail!("a run plugin needs \"run\", such as [\"python\", \"{{plugin}}/main.py\"]"),
        "audit" | "prompt" | "run" => Ok(()),
        k => bail!("\"kind\" is \"{k}\", but it must be audit, prompt or run"),
    }
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/plugin.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[engine/src/plugin.rs, lines 66 to 79](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs#L66-L79)

## See also

- [engine/src/plugin.rs](../source/engine-plugin.md)
