# connections in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn connections(&self) -> Vec<Connection>
```

## Source

```
        pub fn connections(&self) -> Vec<Connection> {
            crate::watchdog::circuits::network::from_lsof(&ask(Path::new("/usr/sbin/lsof"), &["-nP", "-a", "-p", &self.pid.to_string(), "-iTCP", "-Fn"]).unwrap_or_default())
        }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 197 to 199](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L197-L199)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
