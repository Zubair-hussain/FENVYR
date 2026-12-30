# `row-rule-inset-junction` CSS property: Description

The `row-rule-inset-junction` shorthand property can be used to set the `row-rule-inset-junction-start` and `row-rule-inset-junction-end` properties, insetting or outsetting both the start and end edges of junction segment endpoints occurring at the left and right (or right and left is right to left languages) of row rule segments.

If one value is specified, both properties are set to that value. If two values are specified, `-start` is set to the first value and `-end` is set to the second. Positive values reduce (or inset) the segment size, while negative values and the [`overlap-join` keyword](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/row-rule-inset-junction-end#the_overlap-join_value) increase (or outset) it. The default value is `0`.

The `row-rule-inset-junction` property is a constituent property of a few [shorthand properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Shorthand_properties):

- To inset both row and column segment junction endpoints, the `row-rule-inset-junction` shorthand property, along with the `column-rule-inset-junction` shorthand property, can be set using the `rule-inset-junction` shorthand.

- To inset both row cap and junction segment endpoints, the `row-rule-inset-junction` shorthand property, along with the `row-rule-inset-cap` shorthand property, can be set using the `row-rule-inset` shorthand.

All segment endpoints, including this property's `-cap` and `-column` equivalents, can be set using the `rule-inset` shorthand.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/row-rule-inset-junction. Licence: CC BY-SA 2.5, code examples CC0.
