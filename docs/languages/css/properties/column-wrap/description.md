# `column-wrap` CSS property: Description

The `column-wrap` property can be used to set the columns of a [CSS multi-column layout](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Multicol_layout) to wrap onto a new row when they start to overflow the column width. This is useful for creating more readable layouts when using the `column-count` or `column-width` property to set multiple columns.

Without `column-wrap`, excess columns will overflow to the side, and readers will have to scroll in the inline direction to read all the content. The `column-height` property, along with `column-wrap`, allows you to set a specific height for the columns and wrap them onto a new row of columns when the container edge is reached.

The default value of `column-wrap` is `auto`, which resolves to `wrap` when `column-height` is set to a `<length>` value; `wrap` allows the fixed-height columns to wrap onto multiple rows. When `column-height` is equal to `auto`, `column-wrap: auto` resolves to `nowrap`, allowing the columns to overflow horizontally if a fixed container height is set.

As a result of this default behavior, generally you don't need to explicitly set the `column-wrap` property.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-wrap. Licence: CC BY-SA 2.5, code examples CC0.
