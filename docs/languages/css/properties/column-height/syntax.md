# `column-height` CSS property: Syntax

```css
/* Keyword value */
column-height: auto;

/* <length> value */
column-height: 300px;
column-height: 25em;
column-height: 70vh;

/* Global values */
column-height: inherit;
column-height: initial;
column-height: revert;
column-height: revert-layer;
column-height: unset;
```

### Values

This property is specified as a single value from the following list:

- `auto`
  - : The initial value. If the content container has a set height, the content columns will grow to that height, overflowing to the side if the content doesn't fit inside the container. If the content container does not have a set height, the content will be equally distributed between the columns generated inside the container.
- `&lt;length>`
  - : The height of the columns. Must be non-negative.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-height. Licence: CC BY-SA 2.5, code examples CC0.
