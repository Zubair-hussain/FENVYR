# c in engine/src/watchdog/circuits/network.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn c(here: &str, there: Option<&str>) -> Connection
```

## Source

```
    fn c(here: &str, there: Option<&str>) -> Connection { (here.parse().unwrap(), there.map(|t| t.parse().unwrap())) }
```

[engine/src/watchdog/circuits/network.rs, lines 49 to 49](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/network.rs#L49-L49)

## See also

- [engine/src/watchdog/circuits/network.rs](../source/engine-watchdog-circuits-network.md)
