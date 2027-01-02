# date in engine/src/watchdog/logs/mod.rs

[Documentation](../README.md) · Source reference

Seconds since 1970 as `2027-01-01T12:30:00Z`.

## Signature

```
fn date(s: u64) -> String
```

## Source

```
fn date(s: u64) -> String {
    let z = (s / 86400) as i64 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", yoe + era * 400 + (m <= 2) as i64, s / 3600 % 24, s / 60 % 60, s % 60)
}
```

[engine/src/watchdog/logs/mod.rs, lines 59 to 67](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/logs/mod.rs#L59-L67)

## See also

- [engine/src/watchdog/logs/mod.rs](../source/engine-watchdog-logs-mod.md)
