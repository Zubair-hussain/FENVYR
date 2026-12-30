# Defining rule insets: Insetting segment edges

By default, continuous rules are drawn from one end of the container to the other, and rule segments are drawn from gap edge to gap edge or container edge. There are individual `*-rule-inset-*` CSS properties, such as `row-rule-inset-cap-end`, to control the insetting of both `-start` and `-end`, `-cap` and `-junction` endpoints for both `column-` and `row-` rules (as well as several shorthands for combinations of these eight separate properties).

### The `rule-inset` longhand properties

The longhand properties are written as `[ column | row ]-rule-inset-[ cap | junction ]-[start | end ]`.

The `column-rule-inset-*` properties, including `column-rule-inset-cap-end`, `column-rule-inset-cap-start`, `column-rule-inset-junction-end`, and `column-rule-inset-junction-start`, enable insetting column segment cap or junction endpoints, with each longhand property controlling either the segments' starts or ends.

Similarly, the `row-rule-inset-*` properties, including `row-rule-inset-cap-end`, `row-rule-inset-cap-start`, `row-rule-inset-junction-end`, and `row-rule-inset-junction-start`, enable insetting row segment cap or junction endpoints, controlling the segment starts or ends.

Each longhand property takes one `<inset-value>` as its value, either a `length-percentage` or the `overlap-join` keyword. Length values behave the same for cap and junction endpoints, while percentage values and the `overlap-join` keyword will inset junction endpoints but resolve to `0` for cap endpoints.

### Length inset values

Length values inset segments by the specified value. Positive `<length>` values reduce the segment length by the specified value. Negative values create an outset, extending junction segments into the gap adjacent to the segment endpoint and extending cap segments at the container edge to a point outside of the element's content box.

### Percentage inset values

The effect of percentage values depends on whether the segment endpoint abuts the container edge or a gap. At the container's edge, percentage values are relative to 0, so percentage values never cause cap segment endpoints to extend outside the container content box.

For interior segment endpoints, percentages are relative to the gap at that edge, so relative to the size of the `row-gap` for interior column segment endpoints, and relative to the size of the `column-gap` for interior row segment endpoints.

Setting `column-rule-inset-end: -50%` offsets the bottom of the junction segment halfway through the row gap below the segment, no matter how wide the row gap is.

### The `overlap-join` keyword

If row and column rules don't break, they overlap at junction intersections. Broken rules with junction endpoints set to `overlap-join` also overlap if a perpendicular segment is present to meet the segment endpoint at the interior junction.

The `overlap-join` keyword value offsets the end of interior segments, so they align with the far edge of the rule perpendicular to the rule segment. The value resolves to half the gap size (extending it to the middle of the gap) plus half the rule width.

For example, when `column-rule-inset-start` is set to the `overlap-join` keyword value, the start endpoints of the junction segments extend up into the row gap to meet, or "join", the top edge of the row rule painted in that gap.

When applied to a cap end, the `overlap-join` keyword value resolves to `0`. This is expected at the container's edge. It is useful for interior cap segments, as there is no perpendicular rule at the interior junction for the segment to overlap.

```html
<p>
  <label
    ><input type="checkbox" id="v" /> Set the
    <code>rule-inset-start</code> value to <code>overlap-join</code></label
  >
</p>
```

```css
.grid {
  column-rule-break: intersection;
  rule-width: 10px;
  rule-overlap: column-over-row;
}
:has(#v:checked) .grid {
  rule-inset-start: overlap-join;
}
p {
  margin-left: 1em;
}
```

In this demonstration, try setting the `rule-inset-start` shorthand property to `overlap-join` to see the effect.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps/Rule_insets. Licence: CC BY-SA 2.5, code examples CC0.
