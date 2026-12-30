# `rule-inset-junction` CSS property: Syntax

```css
/* Keywords */
rule-inset-junction: overlap-join;

/* <length-percentage> values */
rule-inset-junction: 0;
rule-inset-junction: 1em;
rule-inset-junction: -5px;
rule-inset-junction: -25%;

/* Two values */
rule-inset-junction: 0 1em;
rule-inset-junction: -5px -25%;
rule-inset-junction: overlap-join 10px;

/* Global values */
rule-inset-junction: inherit;
rule-inset-junction: initial;
rule-inset-junction: revert;
rule-inset-junction: revert-layer;
rule-inset-junction: unset;
```

### Values

This property is specified as one or two values from the following list:

- `overlap-join`
  - : Specifies that the junction segment should extend across the row-rule, resolving to half the `row-gap` value plus half the used `row-rule-width` value.
- `length-percentage`
  - : Specifies the size of the inset. Percentage values are relative to the junction endpoint, which is the `row-gap` value for column segments and the `column-gap` value for row segments.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/rule-inset-junction. Licence: CC BY-SA 2.5, code examples CC0.
