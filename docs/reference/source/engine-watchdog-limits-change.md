# change in engine/src/watchdog/limits.rs

[Documentation](../README.md) · Source reference

`cpu 60`, `gpu 70`, `heat 75` or `reset`.

## Signature

```
pub fn change(&self, text: &str) -> Result<Limits>
```

## Source

```
    pub fn change(&self, text: &str) -> Result<Limits> {
        const USE: &str = "use: watchdog, watchdog cpu N, watchdog gpu N, watchdog heat N or watchdog reset";
        if text == "reset" { return Ok(Limits { keep_env: self.keep_env.clone(), ..Limits::default() }); }
        let (what, n) = text.split_once(' ').context(USE)?;
        let n: u32 = n.trim().trim_end_matches(['%', 'C', 'c', '°']).trim().parse().ok().context(USE)?;
        let mut new = self.clone();
        let (place, range) = match what { "cpu" => (&mut new.cpu, LOAD), "gpu" => (&mut new.gpu, LOAD), "heat" => (&mut new.heat, HEAT), _ => bail!(USE) };
        if !range.contains(&n) { bail!("{what} can be {} to {}, so that the computer stays safe", range.start(), range.end()); }
        *place = n;
        Ok(new)
    }
```

## Called from

- [engine/src/watchdog/limits.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/limits.rs, lines 46 to 56](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs#L46-L56)

## See also

- [engine/src/watchdog/limits.rs](../source/engine-watchdog-limits.md)
