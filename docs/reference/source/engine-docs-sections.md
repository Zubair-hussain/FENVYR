# sections in engine/src/docs.rs

[Documentation](../README.md) · Source reference

The parts of a page. A &quot;#&quot; inside a code block is a comment and not a heading.

## Signature

```
fn sections(page: &str) -> Vec<&str>
```

## Source

````
fn sections(page: &str) -> Vec<&str> {
    let (mut out, mut from, mut at, mut fence) = (vec![], 0, 0, false);
    for l in page.split_inclusive('\n') {
        if l.trim_start().starts_with("```") { fence = !fence; }
        else if !fence && l.starts_with('#') && at > from { out.push(&page[from..at]); from = at; }
        at += l.len();
    }
    out.push(&page[from..]);
    out
}
````

## Called from

- [engine/src/docs.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)

[engine/src/docs.rs, lines 166 to 175](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L166-L175)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
