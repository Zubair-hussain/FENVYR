# from_lsof in engine/src/watchdog/circuits/network.rs

[Documentation](../README.md) · Source reference

Reads what `lsof -nP -iTCP -Fn` prints: `n127.0.0.1:80` or `n10.0.0.2:5-&gt;1.2.3.4:443`.

## Signature

```
pub fn from_lsof(text: &str) -> Vec<Connection>
```

## Source

```
pub fn from_lsof(text: &str) -> Vec<Connection> {
    let ip = |s: &str| -> Option<IpAddr> {
        let host = s.rsplit_once(':')?.0.trim_matches(['[', ']']);
        if host == "*" { Some(Ipv4Addr::UNSPECIFIED.into()) } else { host.parse().ok() }
    };
    text.lines().filter_map(|l| l.strip_prefix('n')).filter_map(|l| match l.split_once("->") { Some((a, b)) => Some((ip(a)?, Some(ip(b)?))), None => Some((ip(l)?, None)) }).collect()
}
```

## Called from

- [engine/src/watchdog/circuits/network.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/network.rs)
- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/circuits/network.rs, lines 38 to 44](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/network.rs#L38-L44)

## See also

- [engine/src/watchdog/circuits/network.rs](../source/engine-watchdog-circuits-network.md)
