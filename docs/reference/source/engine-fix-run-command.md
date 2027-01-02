# run_command in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn run_command(root: &Path, argv: &[String]) -> Result<crate::proc::Output>
```

## Source

```
pub fn run_command(root: &Path, argv: &[String]) -> Result<crate::proc::Output> {
    let exe = which(&argv[0]).with_context(|| format!("{} was not found", argv[0]))?;
    let o = run_with_secrets(Command::new(exe).args(&argv[1..]).env("GOTOOLCHAIN", "local"), root, None, Duration::from_secs(120))?;
    if o.timed_out { bail!("`{}` ran for more than 2 minutes", argv.join(" ")); }
    Ok(o)
}
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/fix.rs, lines 278 to 283](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L278-L283)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
