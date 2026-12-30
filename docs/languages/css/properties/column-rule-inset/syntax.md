# `column-rule-inset` CSS property: Syntax

```css
/* One value */
column-rule-inset: overlap-join;
column-rule-inset: 0;
column-rule-inset: 1em;
column-rule-inset: -5px;
column-rule-inset: -25%;

/* Start and end values */
column-rule-inset: overlap-join 1em;
column-rule-inset: -5px -25%;

/* Cap and junction values */
column-rule-inset: 0 / 1em;
column-rule-inset: -5px / -25%;

/* cap-start cap-end / junction-start junction-end */
column-rule-inset: 0 1em / -5px -25%;
column-rule-inset: -1em 1em / overlap-join 5%;

/* Global values */
column-rule-inset: inherit;
column-rule-inset: initial;
column-rule-inset: revert;
column-rule-inset: revert-layer;
column-rule-inset: unset;
```

### Values

This property is specified as one to four values from the following list:

- `overlap-join`
  - : Specifies that the junction segment should extend across the row-rule, resolving to half the `row-gap` value plus half the used `row-rule-width` value. Resolves to `0` for cap endpoints.
- `length-percentage`
  - : Specifies the size of the inset. [Percentage values](#understanding_percentage_values) are relative to the crossing gap width, which is the width of the `row-gap` for segment endpoints at gap junctions and `0` for endpoints at the container's edge.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-rule-inset. Licence: CC BY-SA 2.5, code examples CC0.
