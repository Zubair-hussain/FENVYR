# count in engine/src/docs.rs

[Documentation](../README.md) · Source reference

How often a word occurs. Short words must stand alone, or &quot;for&quot; is found in &quot;before&quot;.

## Signature

```
fn count(low: &str, term: &str) -> usize
```

## Source

```
fn count(low: &str, term: &str) -> usize {
    let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '_');
    low.match_indices(term).take(400).filter(|(i, _)| term.len() > 4 || edge(low[..*i].chars().next_back()) && edge(low[i + term.len()..].trim_start_matches('s').chars().next())).take(40).count()
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/docs.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/lang.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs)
- [engine/src/main.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/main.rs)
- [engine/src/plugin.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [engine/src/skill.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs)
- [engine/src/watchdog/circuits/secrets.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/secrets.rs)

[engine/src/docs.rs, lines 129 to 132](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L129-L132)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
