# `rule-inset-junction` CSS property: Description

The `rule-inset-junction` shorthand property can be used to set the `row-rule-inset-junction` and `column-rule-inset-junction` properties to the same value in a single declaration, insetting row and column junction segment endpoints by the specified values.

If one value is specified, both properties are set to that value. If two values are specified, `-start` is set to the first value and `-end` is set to the second. Positive values reduce (or inset) the segment size, while negative values and the [`overlap-join` keyword](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/column-rule-inset-junction-end#understanding_junction_endpoints) increase (or outset) it. The default value is `0`.

To inset both cap and junction segment endpoints, the `rule-inset-junction` shorthand property, along with the `rule-inset-cap` shorthand property, can be set using the `rule-inset` shorthand.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/rule-inset-junction. Licence: CC BY-SA 2.5, code examples CC0.
