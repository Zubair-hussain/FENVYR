# `row-gap` CSS property: Syntax

```css
/* Keyword value */
row-gap: normal;

/* <length-percentage> value */
row-gap: 20px;
row-gap: 1em;
row-gap: 3vmin;
row-gap: 0.5cm;
row-gap: 10%;
row-gap: calc(10% - 6px);

/* <line-width> values */
row-gap: thin;
row-gap: medium;
row-gap: thick;

/* Global values */
row-gap: inherit;
row-gap: initial;
row-gap: revert;
row-gap: revert-layer;
row-gap: unset;
```

### Values

This property is specified as a single value from the following list:

- `normal`
  - : For multi-column layout, resolves to `1em`; otherwise `0`. This is the default value.
- `&lt;line-width&gt;`
  - : Sets the size of the gap using the keywords `thin`, `medium`, or `thick`, or a positive `length` value.
- `length-percentage`
  - : Sets a non-negative `&lt;length&gt;` or `&lt;percentage&gt;` value. Percentages are relative to the block-size of the content box or `0`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/row-gap. Licence: CC BY-SA 2.5, code examples CC0.
