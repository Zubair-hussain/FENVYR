# diff in engine/src/fix.rs

[Documentation](../README.md) · Source reference

Unified diff of one changed region, which is all a fix ever makes.

## Signature

```
pub fn diff(file: &str, a: &str, b: &str) -> String
```

## Source

```
pub fn diff(file: &str, a: &str, b: &str) -> String {
    let (x, y): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let pre = x.iter().zip(&y).take_while(|(p, q)| p == q).count();
    let post = x[pre..].iter().rev().zip(y[pre..].iter().rev()).take_while(|(p, q)| p == q).count();
    let (from, xe, ye) = (pre.saturating_sub(2), x.len() - post, y.len() - post);
    let after = post.min(2);
    let mut s = format!("--- a/{file}\n+++ b/{file}\n@@ -{},{} +{},{} @@\n", from + 1, xe + after - from, from + 1, ye + after - from);
    for l in &x[from..pre] { s += &format!(" {l}\n"); }
    for l in &x[pre..xe] { s += &format!("-{l}\n"); }
    for l in &y[pre..ye] { s += &format!("+{l}\n"); }
    for l in &x[xe..xe + after] { s += &format!(" {l}\n"); }
    s
}
```

[engine/src/fix.rs, lines 447 to 459](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L447-L459)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
