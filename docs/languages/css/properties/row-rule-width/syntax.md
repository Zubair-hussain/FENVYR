# `row-rule-width` CSS property: Syntax

```css
/* Keyword values */
row-rule-width: thin;
row-rule-width: medium;
row-rule-width: thick;
row-rule-width: thin, medium, thick;
row-rule-width: thick, repeat(5, thin), thick;
row-rule-width: thick, repeat(auto, thin, medium), thick;

/* Length values */
row-rule-width: 1px;
row-rule-width: 5px;
row-rule-width: 1px, 3px, 5px;
row-rule-width: 5px, repeat(auto, 1px), 10px, 15px;
row-rule-width: 5px, repeat(5, 1px, 3px), 5px;

/* Global values */
row-rule-width: inherit;
row-rule-width: initial;
row-rule-width: revert;
row-rule-width: revert-layer;
row-rule-width: unset;
```

### Values

The `row-rule-width` property accepts a comma-separated list of values, including:

- `<line-width>`
  - : A `&lt;line-width&gt;`: This can be one of the keywords `thin`, `medium`, or `thick`, or a positive `length` value, representing the width of the line. The default value is `medium`.

- `<repeat-line-width>`
  - : A `repeat()` function, with the first argument being an `&lt;integer&gt;` of `1` or more, and one or more `&lt;line-width&gt;` values as subsequent arguments. The integer defines the number of times the `<line-width>` values should be repeated.

- `<auto-repeat-line-width>`
  - : A `repeat()` function, with `auto` as the first argument and one or more `<line-width>` values as subsequent arguments. The provided `<line-width>` values are repeated as many times as needed to fill in values for any row-rules that are not explicitly specified by other components of the property value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/row-rule-width. Licence: CC BY-SA 2.5, code examples CC0.
