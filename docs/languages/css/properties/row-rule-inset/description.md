# `row-rule-inset` CSS property: Description

The `row-rule-inset` shorthand property can be used to set the `row-rule-inset-cap-start`, `row-rule-inset-cap-end` `row-rule-inset-junction-start`, and `row-rule-inset-junction-end` properties, insetting or outsetting all row [cap and junction segment endpoints](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Gaps/Rule_insets#junction_and_cap_edges) in a single declaration. Positive values reduce (or inset) the segment size, while negative values increase (or outset) it. The default value is `0`.

If one value is specified, all four properties are set to that value.

If two values are specified, `row-rule-inset-cap-start` and `row-rule-inset-junction-start` are set to the first value and `row-rule-inset-cap-end` and `row-rule-inset-junction-end` are set to the second.

If there is a slash between the two values, `row-rule-inset-cap-start` and `row-rule-inset-cap-end` are set to the first value while `row-rule-inset-junction-start` and `row-rule-inset-junction-end` are set to the second value.

```css
row-rule-inset: cap / junction;
```

When setting four values, include a slash between the cap and junction values:

```css
row-rule-inset: cap-start cap-end / junction-start junction-end;
```

The `row-rule-inset` property, along with the `column-rule-inset` property, can also be set using the `rule-inset` shorthand.

### Percentage values

What a percentage value is relative to depends on the endpoint's location. Interior endpoint percentage values are relative to the width of the gap the endpoint touches, so generally relative to the `column-gap`, plus any additional spacing added due to `align-content` values. Percentages at container-edge endpoints are relative to `0`. For example, `row-rule-inset: 50%` resolves to half the column-gap at interior junctions and `0` at the container edges.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/row-rule-inset. Licence: CC BY-SA 2.5, code examples CC0.
