# `column-rule-inset-junction-end` CSS property: Syntax

```css
/* Keywords */
column-rule-inset-junction-end: overlap-join;

/* <length-percentage> values */
column-rule-inset-junction-end: 0;
column-rule-inset-junction-end: 1em;
column-rule-inset-junction-end: -5px;
column-rule-inset-junction-end: -25%;

/* Global values */
column-rule-inset-junction-end: inherit;
column-rule-inset-junction-end: initial;
column-rule-inset-junction-end: revert;
column-rule-inset-junction-end: revert-layer;
column-rule-inset-junction-end: unset;
```

### Values

This property is specified as a single value from the following list:

- `overlap-join`
  - : Specifies that the junction segment should extend across the row-rule, resolving to half the `row-gap` value plus half the used `row-rule-width` value.
- `length-percentage`
  - : Specifies the size of the inset. Percentage values are relative to the junction endpoint, which is the `row-gap` value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-rule-inset-junction-end. Licence: CC BY-SA 2.5, code examples CC0.
