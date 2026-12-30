# `column-gap` CSS property: Description

The `column-gap` property sets the size of the gap between an element's columns. The property specifies a fixed-length gutter between items in a container, separating boxes in the container's inline axis. Negative values are invalid. Column gaps in multi-col containers are `1em` wide by default, while no gap is added between grid columns or flex items or rows. See [Defining CSS gaps](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Gaps/Defining_gaps) for more information about gaps by layout type.

Percentages are calculated against the [content box](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_model/Introduction#content_area) size of the container element's inline axis when this size is definite, against `0` otherwise, except in grid layout, for which cyclic percentage sizes resolve against zero for determining intrinsic size contributions but resolve against the element's content box when laying out the contents. See [Specifying gap values as percentages](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Gaps/Defining_gaps#specifying_gap_values_as_percentages) for more information.

The column gap may contain a visible separator as a [gap decoration](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Gaps). To draw a rule between the columns, use the `column-rule` or the `rule` shorthand. The rule appears in the middle of the gap but has no effect on the size of the gap between the columns.

The `column-gap` property, along with the `row-gap` property, can also be set by using the `gap` shorthand, which sets both `row-gap` and `column-gap` in one declaration, in that order.

The `column-gap` property replaced the `grid-column-gap` property, which was initially defined in [CSS grid layout](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout) for creating gaps between grid columns. `grid-column-gap` is now an alias for `column-gap`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-gap. Licence: CC BY-SA 2.5, code examples CC0.
