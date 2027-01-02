# guard in engine/src/fix.rs

[Documentation](../README.md) · Source reference

Turns down answers that make an error disappear without fixing it.

## Signature

```
fn guard(old: &[&str], new: &[String]) -> Result<()>
```

## Source

```
fn guard(old: &[&str], new: &[String]) -> Result<()> {
    let count = |it: &mut dyn Iterator<Item = &str>| it.filter(|l| !l.trim().is_empty()).count();
    let (a, b) = (count(&mut old.iter().copied()), count(&mut new.iter().map(|s| s.as_str())));
    if b == 0 || (a > 3 && b * 10 < a * 6) { bail!("the answer deleted working code"); }
    if b > a * 3 + 12 { bail!("the answer rewrote far more than the problem needs"); }
    let (o, n) = (old.join("\n"), new.join("\n"));
    for s in ["todo!(", "unimplemented!(", "@ts-ignore", "@ts-expect-error", "@ts-nocheck", "as any", "#[allow(", "# type: ignore", "# noqa", "//nolint", "eslint-disable", "#pragma GCC diagnostic", "// ...", "# ...", "rest of the code", "existing code"] {
        if n.matches(s).count() > o.matches(s).count() { bail!("the answer hides the problem with `{s}`"); }
    }
    Ok(())
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/proc.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/fix.rs, lines 395 to 405](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L395-L405)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
