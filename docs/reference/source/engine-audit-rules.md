# rules in engine/src/audit.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn rules() -> Vec<Rule>
```

## Source

```
    fn rules() -> Vec<Rule> { parse(include_str!("../../plugins/sightaud/rules.json")).unwrap() }
```

## Called from

- [engine/src/audit.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)

[engine/src/audit.rs, lines 158 to 158](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs#L158-L158)

## See also

- [engine/src/audit.rs](../source/engine-audit.md)
