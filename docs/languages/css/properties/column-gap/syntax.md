# `column-gap` CSS property: Syntax

```css
/* Keyword value */
column-gap: normal;

/* <length-percentage> value */
column-gap: 3px;
column-gap: 2.5em;
column-gap: 3%;
column-gap: calc(3% - 6px);

/* <line-width> keyword value */
column-gap: thin;
column-gap: medium;
column-gap: thick;

/* Global values */
column-gap: inherit;
column-gap: initial;
column-gap: revert;
column-gap: revert-layer;
column-gap: unset;
```

### Values

This property is specified as a single value from the following list:

- `normal`
  - : For multi-column layout, sets the gap to `1em`; otherwise `0`. This is the default value.
- `&lt;line-width&gt;`
  - : Sets the size of the gap using the keywords `thin`, `medium`, or `thick`, or a positive `length` value.
- `length-percentage`
  - : Sets a non-negative `&lt;length&gt;` or `&lt;percentage&gt;` value. Percentages are relative to the inline-size of the content box.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-gap. Licence: CC BY-SA 2.5, code examples CC0.
