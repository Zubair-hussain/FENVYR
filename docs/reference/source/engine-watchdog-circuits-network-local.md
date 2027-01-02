# local in engine/src/watchdog/circuits/network.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn local(a: &IpAddr) -> bool
```

## Source

```
fn local(a: &IpAddr) -> bool { match a { IpAddr::V4(a) => a.is_loopback(), IpAddr::V6(a) => a.is_loopback() || a.to_ipv4_mapped().is_some_and(|a| a.is_loopback()) } }
```

[engine/src/watchdog/circuits/network.rs, lines 14 to 14](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/network.rs#L14-L14)

## See also

- [engine/src/watchdog/circuits/network.rs](../source/engine-watchdog-circuits-network.md)
