# connections in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn connections(&self) -> Vec<Connection>
```

## Source

```
        pub fn connections(&self) -> Vec<Connection> {
            let sockets: Vec<String> = std::fs::read_dir(format!("/proc/{}/fd", self.pid)).into_iter().flatten().flatten().filter_map(|e| std::fs::read_link(e.path()).ok())
                .filter_map(|l| Some(l.to_str()?.strip_prefix("socket:[")?.strip_suffix(']')?.to_string())).collect();
            ["tcp", "tcp6"].iter().flat_map(|t| crate::watchdog::circuits::network::from_proc(&std::fs::read_to_string(format!("/proc/{}/net/{t}", self.pid)).unwrap_or_default(), &sockets)).collect()
        }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 191 to 195](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L191-L195)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
