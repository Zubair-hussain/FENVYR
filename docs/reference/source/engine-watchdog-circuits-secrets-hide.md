# hide in engine/src/watchdog/circuits/secrets.rs

[Documentation](../README.md) · Source reference

Takes them out of `cmd` and says how many. What Fenvyr set itself stays.

## Signature

```
pub fn hide(cmd: &mut Command, names: impl Iterator<Item = String>, keep: &[String]) -> usize
```

## Source

```
pub fn hide(cmd: &mut Command, names: impl Iterator<Item = String>, keep: &[String]) -> usize {
    let set: Vec<String> = cmd.get_envs().map(|(k, _)| k.to_string_lossy().into_owned()).collect();
    names.filter(|n| looks_secret(n) && !keep.iter().chain(&set).any(|k| k.eq_ignore_ascii_case(n))).map(|n| { cmd.env_remove(n); }).count()
}
```

[engine/src/watchdog/circuits/secrets.rs, lines 20 to 23](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/secrets.rs#L20-L23)

## See also

- [engine/src/watchdog/circuits/secrets.rs](../source/engine-watchdog-circuits-secrets.md)
