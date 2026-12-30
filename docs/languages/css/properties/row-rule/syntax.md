# `row-rule` CSS property: Syntax

```css
/* One value */
row-rule: dotted;
row-rule: solid 8px;
row-rule: solid blue;
row-rule: thick inset blue;

/* Multiple values */
row-rule: groove, dashed, solid;
row-rule:
  dotted medium blue,
  dashed magenta 1px,
  outset green 5px;
row-rule:
  solid #0ff,
  repeat(3, dashed magenta 1px, outset green 5px);
row-rule:
  inset 3px yellow,
  repeat(auto, dashed magenta 1px, groove green 5px);

/* Global values */
row-rule: inherit;
row-rule: initial;
row-rule: revert;
row-rule: revert-layer;
row-rule: unset;
```

### Values

This property is specified as a comma-separated list of values. Each value can be one of the following value types:

- `<gap-rule>`
  - : Specified as one, two, or three of the values listed below, in any order.
    - `<'line-width'>`
      - : A `&lt;line-width&gt;`: a positive `&lt;length&gt;` or one of the three keywords, `thin`, `medium`, or `thick`. The default value is `medium`. See `row-rule-width`.
    - `<'line-style'>`
      - : A `&lt;line-style&gt;`: one of `none`, `hidden`, `dotted`, `dashed`, `solid`, `double`, `groove`, `ridge`, `inset`, or `outset`. The default value is `none`. See `row-rule-style`.
    - `<'color'>`
      - : A `&lt;color&gt;` value representing the color of the line. The default value is `currentcolor`. See `row-rule-color`.

- `<gap-repeat-rule>`
  - : A `repeat()` function, with an `&lt;integer&gt;` of `1` or more as the first argument and one or more `<gap-rule>` values as subsequent arguments. The `<integer>` specifies how many times the list of `<gap-rule>` values should be repeated.

- `<gap-auto-repeat-rule>`
  - : A `repeat()` function, with `auto` as the first argument and one or more `<gap-rule>` values as subsequent arguments. The provided list of `<gap-rule>` values is repeated as many times as needed to fill in values for any row-rules that are not explicitly specified by other components of the property value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/row-rule. Licence: CC BY-SA 2.5, code examples CC0.
