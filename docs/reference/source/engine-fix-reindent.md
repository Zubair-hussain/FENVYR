# reindent in engine/src/fix.rs

[Documentation](../README.md) · Source reference

Small models often drop the indentation the whole block shares.

## Signature

```
fn reindent(old: &[&str], new: &str) -> Vec<String>
```

## Source

```
fn reindent(old: &[&str], new: &str) -> Vec<String> {
    let ind = |l: &str| l.len() - l.trim_start().len();
    let first = |ls: &[&str]| ls.iter().find(|l| !l.trim().is_empty()).map(|l| l.to_string()).unwrap_or_default();
    let mut ls: Vec<&str> = new.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    // Keep blank lines at the edges the same as in the original.
    while ls.first().is_some_and(|l| l.trim().is_empty()) { ls.remove(0); }
    while ls.last().is_some_and(|l| l.trim().is_empty()) { ls.pop(); }
    let (a, b) = (first(old), first(&ls));
    let pad = if ind(&a) > ind(&b) { a[..ind(&a) - ind(&b)].to_string() } else { String::new() };
    let mut out: Vec<String> = old.iter().take_while(|l| l.trim().is_empty()).map(|l| l.to_string()).collect();
    if out.len() < old.len() {
        out.extend(ls.iter().map(|l| if l.is_empty() { String::new() } else { format!("{pad}{l}") }));
        let blanks: Vec<String> = old.iter().rev().take_while(|l| l.trim().is_empty()).map(|l| l.to_string()).collect();
        out.extend(blanks);
    }
    out
}
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 355 to 371](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L355-L371)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
