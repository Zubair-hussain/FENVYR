# ask in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

Runs a small tool of the system and returns what it prints.

## Signature

```
fn ask(exe: &Path, args: &[&str]) -> Option<String>
```

## Source

```
fn ask(exe: &Path, args: &[&str]) -> Option<String> {
    let mut c = Command::new(exe);
    c.args(args).stdin(Stdio::null()).stderr(Stdio::null());
    helper(&mut c);
    c.output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}
```

[engine/src/watchdog/computer.rs, lines 13 to 18](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L13-L18)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
