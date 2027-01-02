# connections in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn connections(&self) -> Vec<Connection>
```

## Source

```
        pub fn connections(&self) -> Vec<Connection> {
            let ours4 = table::<MIB_TCPROW_OWNER_PID>(2).into_iter().filter(|r| r.dwOwningPid == self.pid).map(|r| {
                let ip = |a: u32| Ipv4Addr::from(a.to_ne_bytes()).into();
                (ip(r.dwLocalAddr), (r.dwState != MIB_TCP_STATE_LISTEN as u32).then(|| ip(r.dwRemoteAddr)))
            });
            let ours6 = table::<MIB_TCP6ROW_OWNER_PID>(23).into_iter().filter(|r| r.dwOwningPid == self.pid).map(|r| {
                (Ipv6Addr::from(r.ucLocalAddr).into(), (r.dwState != MIB_TCP_STATE_LISTEN as u32).then(|| Ipv6Addr::from(r.ucRemoteAddr).into()))
            });
            ours4.chain(ours6).collect()
        }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 90 to 99](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L90-L99)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
