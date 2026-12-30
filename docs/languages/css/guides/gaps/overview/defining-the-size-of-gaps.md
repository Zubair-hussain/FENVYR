# CSS gaps and gap decoration property overview: Defining the size of gaps

The `gap` shorthand and its constituent properties (`column-gap` and `row-gap`) let you specify the spacing between adjacent columns and rows within a given layout context. This spacing creates the gaps in which rules can be drawn.

- `column-gap`: A `&lt;line-width&gt;` or `&lt;length-percentage&gt;`: This can be one of the keywords `thin`, `medium`, or `thick`, or a positive `length` or `percentage` value, defining the width of the gap between columns. The default is `0` in flexbox and grid, and `1em` in multi-column layout.
- `row-gap`: The same vocabulary as `column-gap`, defining the width of the gap between rows.
- `gap`: Taking one or two values, sets both the `row-gap` and `column-gap` values at once, in that order.

While these properties may seem intuitive at first, the default size and how [percentage values for gap values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Gaps/Defining_gaps#specifying_gap_values_as_percentages) are handled differ by layout type and whether the container has a fixed size. See the [Defining CSS gaps](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Gaps/Defining_gaps) guide to learn how to size gaps in grid, flexbox, and multi-column layouts, including how percentage values are resolved.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps/Overview. Licence: CC BY-SA 2.5, code examples CC0.
