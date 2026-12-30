# `rule-width` CSS property: Syntax

```css
/* Keyword values */
rule-width: thin;
rule-width: medium;
rule-width: thick;
rule-width: thin, medium, thick;
rule-width: thick, repeat(5, thin), thick;
rule-width: thick, repeat(auto, thin, medium), thick;

/* Length values */
rule-width: 1px;
rule-width: 5px;
rule-width: 1px, 3px, 5px;
rule-width: 5px, repeat(auto, 1px), 10px, 15px;
rule-width: 5px, repeat(5, 1px, 3px), 5px;

/* Global values */
rule-width: inherit;
rule-width: initial;
rule-width: revert;
rule-width: revert-layer;
rule-width: unset;
```

### Values

The `rule-width` property accepts a comma-separated list of values, including:

- `<line-width>`
  - : A `line-width`: This can be one of the keywords `thin`, `medium`, or `thick`, or a positive `length` value, representing the width of the line. The default value is `medium`.

- `<repeat-line-width>`
  - : A `repeat()` function, with the first argument being an `&lt;integer&gt;` of `1` or more, and one or more `&lt;line-width&gt;` values as subsequent arguments. The integer defines the number of times the `<line-width>` values should be repeated.

- `<auto-repeat-line-width>`
  - : A `repeat()` function, with `auto` as the first argument and one or more `<line-width>` values as subsequent arguments. The provided `<line-width>` values are repeated as many times as needed to fill in values for any rules that are not explicitly specified by other components of the property value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/rule-width. Licence: CC BY-SA 2.5, code examples CC0.
