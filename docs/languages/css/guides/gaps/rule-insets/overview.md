# Defining rule insets: Overview

By default, there are no gaps between grid rows, grid columns, flex rows, or flex items, while there is a `1em` wide gap between columns in multi-column layouts. With the `gap` shorthand and its constituent properties, you can control the spacing between adjacent columns and rows (and flex items) within a given layout context. See [defining CSS gaps](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Gaps/Defining_gaps) to learn about defining gaps in grid, flexbox, and multi-column layouts.

By default, only whitespace is added between rows and columns. You can add a rule within the gaps using the `rule` shorthand and its constituent properties, defining the rule's color, width, and style. The rule must have a visible style to be rendered. See [Defining CSS gap rules](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Gaps/Defining_rules) to learn more about defining CSS gap rules.

By default, in grid and multi-column layouts, row and column rules span the full width of the row or the full height of the column, respectively. In flexbox, the rules between flex lines span the entire container. By default, these rules start and end at the container's [content box](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/box-edge#content-box) edge. CSS gap module `*-rule-inset-cap-*` properties enable insetting or outsetting the start and end of these unbroken rules.

Rules between flex items in multi-line flex containers don't span the entire container. Rather, the rule segments between flex items span the cross-dimension of the flex line. When both horizontal and vertical rules are set and they intersect, the rules are broken into **segments**. Rule segments can also be inset or outset at one or both edges. The CSS gap module `*-rule-inset-junction-*` properties enable insetting or outsetting the start and ends of these rule segments at interior junctions where a segment meets or intersects another segment, while the `*-rule-inset-cap-*` properties are used to inset the edges that abut the container's edge, and those at intersections where no other rule segments meet or intersect the segment.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps/Rule_insets. Licence: CC BY-SA 2.5, code examples CC0.
