# `rule-break` CSS property: Syntax

```css
/* Keyword values */
rule-break: none;
rule-break: normal;
rule-break: intersection;

/* Global values */
rule-break: inherit;
rule-break: initial;
rule-break: revert;
rule-break: revert-layer;
rule-break: unset;
```

### Values

This property is specified as a single keyword from the following list:

- `none`
  - : There are no breaks where row and column rules intersect; rather, a single continuous decoration is painted from one end of each gap to the other.
- `normal`
  - : In flex and grid containers, behaves as `none`. In multi-col, `column-rule-break` behaves as `intersection` and `row-rule-break` behaves as `none`. This is the default value.
- `intersection`
  - : Rules always break when they intersect a gap, with rule segments starting and ending at container and gap edges.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/rule-break. Licence: CC BY-SA 2.5, code examples CC0.
