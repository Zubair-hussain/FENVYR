# CSS gaps

The **CSS gaps** module lets you specify spacing, or "gaps", between items in [multi-column](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Multicol_layout), [flexbox](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Flexible_box_layout), and [grid](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout) layouts. The [CSS multi-column layout](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Multicol_layout) module originally defined gaps and rules that control the spacing between columns in multi-column containers. This module expands on these visible separators, called _gap decorations_, extending it to grid and flexbox.

While `margin` and `padding` specify visual spacing around individual boxes, the properties in this module enable specifying the spacing between adjacent boxes within a given layout context for layouts that have gutters and gaps, when the spacing is different between sibling boxes as opposed to between the first box, last box, and the container's edge. You can show rules in every gap or in a subset of gaps, defining fully animatable rule widths, colors, and insets.

Gap decorations are painted within a gap as one or more gap decoration segments, with segments occurring between any two adjacent items.
When all segments are drawn, column and row rules span the entire height and width of the container. The `rule-visibility-items` property defines whether segments are to be drawn around areas that are not occupied by items. The `rule-break` properties determine if lines break when they intersect a gap, while `rule-inset` defines where segments start and end when rules do break. If they don't break, the `rule-overlap` property defines the painting order of the rules.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps. Licence: CC BY-SA 2.5, code examples CC0.
