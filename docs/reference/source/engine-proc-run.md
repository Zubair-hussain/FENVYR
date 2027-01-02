# run in engine/src/proc.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn run(cmd: &mut Command, dir: &Path, input: Option<&str>, limit: Duration) -> Result<Output>
```

## Source

```
pub fn run(cmd: &mut Command, dir: &Path, input: Option<&str>, limit: Duration) -> Result<Output> {
    watchdog::hide_secrets(cmd);
    run_with_secrets(cmd, dir, input, limit)
}
```

[engine/src/proc.rs, lines 39 to 42](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs#L39-L42)

## See also

- [engine/src/proc.rs](../source/engine-proc.md)
