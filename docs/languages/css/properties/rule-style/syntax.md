# `rule-style` CSS property: Syntax

```css
/* One value */
rule-style: none;
rule-style: hidden;
rule-style: dotted;
rule-style: dashed;
rule-style: solid;
rule-style: double;
rule-style: groove;
rule-style: ridge;
rule-style: inset;
rule-style: outset;

/* Multiple values */
rule-style: groove, double, dashed;
rule-style: solid, repeat(5, ridge), solid;
rule-style: dotted, repeat(auto, inset, outset), dotted;

/* Global values */
rule-style: inherit;
rule-style: initial;
rule-style: revert;
rule-style: revert-layer;
rule-style: unset;
```

### Values

The `rule-style` property accepts a comma-separated list of values, including:

- `<line-style>`
  - : A `&lt;line-style&gt;`: one of `none`, `hidden`, `dotted`, `dashed`, `solid`, `double`, `groove`, `ridge`, `inset`, or `outset`. The default value is `none`.

- `<repeat-line-style>`
  - : A `repeat()` function, with the first argument being an `&lt;integer&gt;` of `1` or more, and subsequent arguments being `&lt;line-style&gt;` values. The integer specifies how many times the `<line-style>` values should be repeated.

- `<auto-repeat-line-style>`
  - : A `repeat()` function, with `auto` as the first argument and one or more `<line-style>` values as subsequent arguments. The provided `<line-style>` values are repeated as many times as needed to fill in values for any rules that are not explicitly specified by other components of the property value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/rule-style. Licence: CC BY-SA 2.5, code examples CC0.
