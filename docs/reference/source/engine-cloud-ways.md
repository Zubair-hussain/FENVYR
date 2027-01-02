# ways in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

One line for curl for every address of the service.

## Signature

```
fn ways(&self) -> Vec<String>
```

## Source

```
    fn ways(&self) -> Vec<String> {
        let Some(host) = self.address.strip_prefix("https://") else { return vec![] };
        let at = if host.contains(':') { host.to_string() } else { format!("{host}:443") };
        let mut all: Vec<IpAddr> = at.to_socket_addrs().map(|a| a.map(|a| a.ip()).collect()).unwrap_or_default();
        all.sort_by_key(|a| a.is_ipv6());
        all.dedup();
        all.iter().map(|a| match a { IpAddr::V4(a) => format!("resolve = \"{at}:{a}\"\n"), IpAddr::V6(a) => format!("resolve = \"{at}:[{a}]\"\n") }).collect()
    }
```

[engine/src/cloud.rs, lines 118 to 125](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L118-L125)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
