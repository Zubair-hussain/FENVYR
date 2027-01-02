# markup in engine/src/audit.rs

[Documentation](../README.md) · Source reference

A page without its comments and without what is inside scripts and styles. Everything stays at its place, so positions are still right.

## Signature

```
fn markup(src: &str) -> String
```

## Source

```
fn markup(src: &str) -> String {
    static OUT: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r"(?is)<!--.*?-->|<script\b[^>]*>(.*?)</script>|<style\b[^>]*>(.*?)</style>").unwrap());
    let mut b = src.as_bytes().to_vec();
    for c in OUT.captures_iter(src) {
        let m = c.get(1).or_else(|| c.get(2)).or_else(|| c.get(0)).unwrap();
        for x in &mut b[m.range()] { if *x != b'\n' { *x = b' '; } }
    }
    String::from_utf8(b).unwrap_or_default()
}
```

## Called from

- [engine/src/audit.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)

[engine/src/audit.rs, lines 66 to 74](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs#L66-L74)

## See also

- [engine/src/audit.rs](../source/engine-audit.md)
