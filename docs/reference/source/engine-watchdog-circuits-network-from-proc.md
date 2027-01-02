# from_proc in engine/src/watchdog/circuits/network.rs

[Documentation](../README.md) · Source reference

Reads `/proc/net/tcp` and `/proc/net/tcp6`, for the sockets of one program.

## Signature

```
pub fn from_proc(table: &str, sockets: &[String]) -> Vec<Connection>
```

## Source

```
pub fn from_proc(table: &str, sockets: &[String]) -> Vec<Connection> {
    let ip = |s: &str| -> Option<IpAddr> {
        let hex = s.split(':').next()?;
        let words: Vec<u32> = (0..hex.len() / 8).map(|i| u32::from_str_radix(&hex[i * 8..i * 8 + 8], 16).ok()).collect::<Option<_>>()?;
        // Every group of four bytes is written in the order of the processor.
        let b: Vec<u8> = words.iter().flat_map(|w| w.to_ne_bytes()).collect();
        match b.len() { 4 => Some(Ipv4Addr::new(b[0], b[1], b[2], b[3]).into()), 16 => Some(Ipv6Addr::from(<[u8; 16]>::try_from(b).ok()?).into()), _ => None }
    };
    table.lines().skip(1).filter_map(|l| {
        let f: Vec<&str> = l.split_whitespace().collect();
        if !sockets.iter().any(|s| s == f.get(9).unwrap_or(&"")) { return None; }
        Some((ip(f[1])?, if f[3] == "0A" { None } else { Some(ip(f[2])?) }))
    }).collect()
}
```

## Called from

- [engine/src/watchdog/circuits/network.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/network.rs)
- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/circuits/network.rs, lines 21 to 34](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/network.rs#L21-L34)

## See also

- [engine/src/watchdog/circuits/network.rs](../source/engine-watchdog-circuits-network.md)
