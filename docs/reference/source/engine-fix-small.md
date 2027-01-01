# small in engine/src/fix.rs

[Documentation](../README.md) · Source reference

A few lines, or the whole function when it is short: half a function invites a small model to make up the other half.

## Signature

```
fn small(text: &str, lang: Lang, ix: &Index, t: &Diagnostic) -> Window
```

## Source

```
    fn small(text: &str, lang: Lang, ix: &Index, t: &Diagnostic) -> Window {
        let f = Window::function(text, lang, ix, t, 14);
        if f.end - f.start <= 14 { f } else { Window::around(text, t.line, 4) }
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 324 to 327](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L324-L327)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
