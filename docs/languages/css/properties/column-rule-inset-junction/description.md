# `column-rule-inset-junction` CSS property: Description

The `column-rule-inset-junction` shorthand property can be used to set the `column-rule-inset-junction-start` and `column-rule-inset-junction-end` properties, insetting or outsetting both the top and bottom endpoints of column rule segments that are junction segments.

If one value is specified, both properties are set to that value. If two values are specified, `-start` is set to the first value and `-end` is set to the second. Positive values reduce (or inset) the segment size, while negative values and the [`overlap-join` keyword](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/column-rule-inset-junction-end#the_overlap-join_value) increase (or outset) it. The default value is `0`.

The `column-rule-inset-junction` property is a constituent property of a few [shorthand properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Shorthand_properties):

- To inset both column and row segment junction endpoints, the `column-rule-inset-junction` shorthand property, along with the `row-rule-inset-junction` shorthand property, can be set using the `rule-inset-junction` shorthand.

- To inset both column cap and junction segment endpoints, the `column-rule-inset-junction` shorthand property, along with the `column-rule-inset-cap` shorthand property, can be set using the `column-rule-inset` shorthand.

All segment endpoints, including this property's `-cap` and `-row` equivalents, can be set using the `rule-inset` shorthand.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-rule-inset-junction. Licence: CC BY-SA 2.5, code examples CC0.
