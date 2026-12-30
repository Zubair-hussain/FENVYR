# `row-rule-inset` CSS property: Syntax

```css
/* One value */
row-rule-inset: overlap-join;
row-rule-inset: 0;
row-rule-inset: 1em;
row-rule-inset: -5px;
row-rule-inset: -25%;

/* Start and end values */
row-rule-inset: overlap-join 1em;
row-rule-inset: -5px -25%;

/* Cap and junction values */
row-rule-inset: 0 / 1em;
row-rule-inset: -5px / -25%;

/* cap-start cap-end / junction-start junction-end */
row-rule-inset: 0 1em / -5px -25%;
row-rule-inset: -1em 1em / overlap-join 5%;

/* Global values */
row-rule-inset: inherit;
row-rule-inset: initial;
row-rule-inset: revert;
row-rule-inset: revert-layer;
row-rule-inset: unset;
```

### Values

This property is specified as one to four values from the following list:

- `overlap-join`
  - : Specifies that the junction segment should extend across the column-rule, resolving to half the `column-gap` value plus half the used `column-rule-width` value. Resolves to `0` for cap endpoints.
- `length-percentage`
  - : Specifies the size of the inset. [Percentage values](#understanding_percentage_values) are relative to the crossing gap width, which is the width of the `column-gap` for segment endpoints at gap junctions and `0` for endpoints at the container's edge.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/row-rule-inset. Licence: CC BY-SA 2.5, code examples CC0.
