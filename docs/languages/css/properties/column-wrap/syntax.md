# `column-wrap` CSS property: Syntax

```css
/* Keyword values */
column-wrap: auto;
column-wrap: nowrap;
column-wrap: wrap;

/* Global values */
column-wrap: inherit;
column-wrap: initial;
column-wrap: revert;
column-wrap: revert-layer;
column-wrap: unset;
```

### Values

This property is specified as one of the following keyword values:

- `auto`
  - : The initial value. If the content container's `column-height` is set to a `&lt;length>`, `auto` resolves to `wrap`, otherwise it resolves to `nowrap`.
- `nowrap`
  - : Columns overflow in the inline direction.
- `wrap`
  - : Overflow columns are placed in a new row in the block direction.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-wrap. Licence: CC BY-SA 2.5, code examples CC0.
