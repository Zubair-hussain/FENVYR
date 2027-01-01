# summary in engine/src/fix.rs

[Documentation](../README.md) · Source reference

Command output without the runtime&#x27;s own stack frames.

## Signature

```
fn summary(out: &str) -> String
```

## Source

```
fn summary(out: &str) -> String {
    let keep: Vec<&str> = out.lines().map(|l| l.trim_end()).filter(|l| !l.trim().is_empty() && !["node:internal", "Node.js v", "at Module.", "at Object.<anonymous>", "at wrapModuleLoad", "RUST_BACKTRACE", "generatedMessage", "diff: 'simple'", "throw new AssertionError", "node:assert:", "code: 'ERR_"].iter().any(|x| l.contains(x))).collect();
    let part = if out.contains("Traceback (most recent call last)") { &keep[keep.len().saturating_sub(12)..] } else { &keep[..keep.len().min(16)] };
    let first = error_line(out);
    let body: String = part.join("\n").chars().take(1000).collect();
    if first.is_empty() || body.starts_with(&first) { body } else { format!("{first}\n{body}") }
}
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 294 to 300](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L294-L300)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
