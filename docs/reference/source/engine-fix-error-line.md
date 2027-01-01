# error_line in engine/src/fix.rs

[Documentation](../README.md) · Source reference

The line that names the error. Python puts it last, the others first.

## Signature

```
pub fn error_line(out: &str) -> String
```

## Source

```
pub fn error_line(out: &str) -> String {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\s*(?:\w*\.)*\w*(?:error|exception)\b(?:\s*\[[^\]]*\])?\s*:?|panicked at|^panic:|^\s*\S+_test\.go:\d+:|assertion|^fatal").unwrap());
    let mut hits = out.lines().filter(|l| RE.is_match(l) && !l.contains("node:internal") && !l.trim_start().starts_with("throw "));
    let hit = if out.contains("Traceback (most recent call last)") { hits.next_back() } else { hits.next() };
    hit.unwrap_or("").trim().to_string()
}
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 286 to 291](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L286-L291)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
