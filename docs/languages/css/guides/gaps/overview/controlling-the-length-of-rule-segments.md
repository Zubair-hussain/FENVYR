# CSS gaps and gap decoration property overview: Controlling the length of rule segments

The `*-rule-inset-*` properties let you change the lengths of rule segments by shortening or lengthening them. They adjust the segment ends relative to where each segment would normally start or end.

By default, continuous rules are drawn from one end of the container to the other. The rules end at the container edge where no other rule segments are present; these rules have two _cap_ segment endpoints. The start is the _cap-start_ edge, and the end is the _cap-end_ edge.

When a rule breaks into segments, the edge type depends on whether it meets other rule segments at that edge. Column rules intersect row rules at interior _junctions_. When a rule segment starts or ends at an interior junction where other rule segments are present, those edges are _junction-start_ and _junction-end_ edges, respectively.

The `*-rule-inset-junction-*` properties define the endpoints at gap junctions where other segments are present. The `*-rule-inset-cap-*` properties, on the other hand, adjust endpoints where no other rule segments are present. These include endpoints at the container's inline and block edges and at intersections where the `rule-visibility-items` property prevents other segments from being painted.

In the following example, the column rules are continuous but shortened by `10px` at both the top and bottom using the `column-rule-inset-cap` shorthand property. The row rules are split into segments at the column gap edges using the `row-rule-break` property. We've set `row-rule-inset-cap` to `-20px` to extend their cap ends outward by `20px`. We've also set `row-rule-inset-junction` to `10px` to shorten the segments by `10px` at their junction ends. Alternatively, we could have set the `row-rule-inset` shorthand to `-20px / 10px`, which defines the cap and junction insets in that order.

```css
.grid {
  row-rule-break: intersection;
  column-rule-inset-cap: 10px;
  row-rule-inset-cap: -20px;
  row-rule-inset-junction: 10px;
}
```

```css
.grid {
  row-rule-style: solid;
}

@supports not (row-rule-inset-cap: -20px) {
  body::before {
    content: "Your browser doesn't support all the gap decoration properties.";
  }
}
```

```html
<div class="grid">
  <div>1</div>
  <div>2</div>
  <div>3</div>
  <div>4</div>
  <div>5</div>
  <div>6</div>
  <div>7</div>
  <div>8</div>
  <div>9</div>
</div>
```

### Column rule inset properties

The `column-rule-inset-*` properties enable insetting column segment cap and junction edges, controlling the segment starts, ends, or both.

#### Column rule inset cap properties

The `column-rule-inset-cap-*` properties specify the space between a segment endpoint and the container edge or a gap junction where no other gap decoration segments exist. Positive values make the segment shorter, while negative values make the segments longer. The properties accept `<inset-value>` values: either a `<length-percentage>` or the `overlap-join` keyword. A `<length-percentage>` defines the space between the top or bottom of the column segment and the adjacent row gap or container edge. The `overlap-join` keyword resolves to `0` for cap edges. If the segment ends at the container's edge, percentage values resolve to `0`. Otherwise, percentages are relative to the row gap size, plus any spacing added by the `align-content` property.

- `column-rule-inset-cap-end`: Defines the space between the end, or top, of the column rule segment and, depending on whether the segment starts at the top of the container or at an interior junction, either the start edge of the container or the bottom edge of the row gutter, respectively.

- `column-rule-inset-cap-start`: Defines the space between the start, or top, of the column rule segment and, depending on whether the segment starts at the top of the container or at an interior junction, either the start edge of the container or the bottom edge of the row gutter, respectively.

- `column-rule-inset-cap` shorthand: Specifies both the `column-rule-inset-cap-start` and `column-rule-inset-cap-end` as one or two `<inset-value>` values. If you specify only one value, both properties are set to that value. If you specify two values, the first sets `column-rule-inset-cap-start` and the second sets `column-rule-inset-cap-end`.

#### Column rule inset junction properties

The `column-rule-inset-junction-*` properties specify the space between the segment and the edge of the row gutter at junctions with other rule segments. Positive values make the segment smaller, while negative values and the `overlap-join` keyword value make the segments longer. Percentage values are relative to the row gap size, plus spacing added by the `align-content` property.

- `column-rule-inset-junction-end`: Defines the space between the end, or bottom, of the column rule segment and the top edge of the row gutter below the segment.

- `column-rule-inset-junction-start`: Defines the space between the start, or top, of the column rule segment and the bottom edge of the row gutter above the segment.

- `column-rule-inset-junction` shorthand: Specifies both the `column-rule-inset-junction-start` and `column-rule-inset-junction-end` properties as one or two values. If you specify only one value, both properties are set to that value. If you specify two values, the first sets `column-rule-inset-junction-start` and the second sets `column-rule-inset-junction-end`.

#### Column cap and junction shorthand properties

You can use the `column-rule-inset-*` properties to set cap and junction insets to the same value, while the `column-rule-inset` shorthand can be used to set the edges to independent values:

- `column-rule-inset-end`: The single `<inset-value>` sets both the `column-rule-inset-cap-end` and `column-rule-inset-junction-end` to the same value.

- `column-rule-inset-start`: The single `<inset-value>` sets both the `column-rule-inset-cap-start` and `column-rule-inset-junction-start` to the same value.

- `column-rule-inset` shorthand: Specifies the `column-rule-inset-cap-start`, `column-rule-inset-cap-end`, `column-rule-inset-junction-start`, and `column-rule-inset-junction-end` properties as one to four `<inset-value>` values. If you set the cap insets to different values from the junction insets, separate them with a slash (`/`). This property offers more control than the `column-rule-inset-end` and `column-rule-inset-start` shorthands, letting you set cap and junction edges to different values.

### Row inset properties

The `row-rule-inset-*` properties let you change the lengths of row segments by shortening or lengthening them. They adjust the row segment ends relative to where each row segment would normally start or end. Whether the left or right is the start edge depends on the writing mode: in left-to-right languages, like English, the start is the left edge, and the end is the right edge.

#### Row rule inset cap properties

As with the `column-rule-inset-cap-*` properties, the `row-rule-inset-cap-*` properties specify the space between the segment cap edge and the container or gap junction where no other segments exist. The `<length-percentage>` values define the space between the left or right of the segment and the right or left of the column gutter at interior junctions where no other gap decoration segment exists, or the left or right edge of the container. Percentages are relative to the size of the abutting column gap, plus any additional spacing added by `justify-content` property. If the end of the segment is the edge of the container, percentages resolve to `0`. The `overlap-join` value also resolves to `0`.

- `row-rule-inset-cap-end`: Defines the space between the end of the row segment and the edge of the container or the edge of a column gap where no other gap decoration segment exists; whether this is the left or the right edge of the segment depends on the writing mode.

- `row-rule-inset-cap-start`: The same as `row-rule-inset-cap-end`, but for the start edge instead of the end edge of the segment.

- `row-rule-inset-cap` shorthand: One or two `<inset-value>` values setting the `row-rule-inset-cap-start` and the `row-rule-inset-cap-end` values. If you specify only one value, both properties are set to that value. If you specify two values, `row-rule-inset-cap-start` is set to the first value and `row-rule-inset-cap-end` is set to the second value.

#### Row rule inset junction properties

The `row-rule-inset-junction-*` properties specify the space between the segment and the edge of the column gutter at junctions with other rule segments. Positive values make the segments smaller, while negative values and the `overlap-join` keyword value make the segments longer. Percentage values are relative to the column gap size, plus spacing added by the `justify-content` property.

- `row-rule-inset-junction-end`: Defines the space between the end of the segment and the start of the column gap. Whether the `end` is the left or the right side of the segment depends on the writing mode.

- `row-rule-inset-junction-start`: Defines the space between the start of the segment and the end of the column gap.

- `row-rule-inset-junction` shorthand: One or two `<inset-value>` values setting the `row-rule-inset-junction-start` and the `row-rule-inset-junction-end` values. If you specify only one value, both properties are set to that value. If you specify two values, the first specifies `row-rule-inset-junction-start` and the second specifies `row-rule-inset-junction-end`.

#### Row cap and junction shorthand properties

You can use the `row-rule-inset-*` properties to set cap and junction insets to the same value, while the `row-rule-inset` shorthand can be used to set row segment edges to independent values:

- `row-rule-inset-end`: Sets both the `row-rule-inset-cap-end` and `row-rule-inset-junction-end` to the same `<inset-value>` value.

- `row-rule-inset-start`: Sets both the `row-rule-inset-cap-start` and `row-rule-inset-junction-start` to the same `<inset-value>` value.

- `row-rule-inset` shorthand: Specifies the `row-rule-inset-cap-start`, `row-rule-inset-cap-end`, `row-rule-inset-junction-start`, and `row-rule-inset-junction-end` properties as one to four `<inset-value>` values. If you set the cap insets to different values from the junction insets, separate them with a slash (`/`). This property offers more control than the `row-rule-inset-end` and `row-rule-inset-start` shorthands, letting you set row cap and junction start and end edges to different values.

### Column and row shorthands

When setting both column and row insets to the same values, you can use a `rule-inset-*` shorthand, including:

- `rule-inset-cap`: Sets `column-rule-inset-cap` and `row-rule-inset-cap` to the same value.

- `rule-inset-junction`: Sets `column-rule-inset-junction` and `row-rule-inset-junction` to the same value.

- `rule-inset-end`: Sets `column-rule-inset-end` and `row-rule-inset-end` to the same value.

- `rule-inset-start`: Sets `column-rule-inset-start` and `row-rule-inset-start` to the same value.

- `rule-inset`: Sets `column-rule-inset` and `row-rule-inset` to the same values. Specifies the `rule-inset-cap-start`, `rule-inset-cap-end`, `rule-inset-junction-start`, and `rule-inset-junction-end` properties as one to four `<inset-value>` values. If you set the cap insets to different values from the junction insets, separate them with a slash (`/`).

See [Defining rule insets](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Gaps/Rule_insets) to learn more about defining CSS gap rule insets, including breaking rules into segments and controlling insets at cap and junction edges.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps/Overview. Licence: CC BY-SA 2.5, code examples CC0.
