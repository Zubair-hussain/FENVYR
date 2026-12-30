# `column-rule-break` CSS property: Syntax

```css
/* Keyword values */
column-rule-break: none;
column-rule-break: normal;
column-rule-break: intersection;

/* Global values */
column-rule-break: inherit;
column-rule-break: initial;
column-rule-break: revert;
column-rule-break: revert-layer;
column-rule-break: unset;
```

### Values

This property is specified as a single keyword from the following list:

- `none`
  - : There are no breaks in column rules when they intersect row gaps; rather, a continuous column rule is painted the whole height of the container, from edge to edge.
- `normal`
  - : In grid and flex containers, behaves as `none`. In multi-col, behaves as `intersection`. This is the default value.
- `intersection`
  - : Column rules always break when they intersect row gaps, with column rule segments starting and ending at container and gap edges.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-rule-break. Licence: CC BY-SA 2.5, code examples CC0.
