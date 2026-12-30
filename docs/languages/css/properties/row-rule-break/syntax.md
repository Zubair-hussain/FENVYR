# `row-rule-break` CSS property: Syntax

```css
/* Keyword values */
row-rule-break: none;
row-rule-break: normal;
row-rule-break: intersection;

/* Global values */
row-rule-break: inherit;
row-rule-break: initial;
row-rule-break: revert;
row-rule-break: revert-layer;
row-rule-break: unset;
```

### Values

This property is specified as a single keyword from the following list:

- `none`
  - : There are no breaks in row rules when they intersect column gaps; rather, a continuous row rule is painted the whole width of the container, from edge to edge.
- `normal`
  - : In grid, flex containers, and multi-col layout, behaves as `none`. This is the default value.
- `intersection`
  - : Row rules always break when they intersect column gaps, with row rule segments starting and ending at container and gap edges.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/row-rule-break. Licence: CC BY-SA 2.5, code examples CC0.
