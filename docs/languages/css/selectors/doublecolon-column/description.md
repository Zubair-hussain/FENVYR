# `::column` CSS pseudo-element: Description

When CSS multi-column layout is used to lay out a container's content in multiple columns (for example, using the `column-count` property), `::column` pseudo-elements are generated to contain each individual column.

The `::column` pseudo-element only accepts scroll snap properties that apply to elements inside a scroll container, including `scroll-margin`, `scroll-snap-align`, and `scroll-snap-stop`.

The `::column` pseudo-element can have a `::scroll-marker` pseudo-element. Other pseudo-elements like `::before` and `::after` are not generated on `::column`. Applying `::column::scroll-marker` creates a marker for every column of the originating [scroll container](https://developer.mozilla.org/en-US/docs/Glossary/Scroll_container), with the `::scroll-marker` pseudo-elements inheriting from the `::column` pseudo-element's originating element rather than the `::column` itself.

This is useful for [CSS carousels](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Overflow/Carousels) — `::column` can be used to generate `::scroll-marker` pseudo-elements for each column, and set them as [snap targets](https://developer.mozilla.org/en-US/docs/Glossary/Scroll_snap#snap_target) using [CSS scroll snap](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll_snap).

While the styling that can be applied to `::column` is very limited, it may be expanded in the future. Any properties and values supported in the future will be limited to ones that do not affect layout.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::column. Licence: CC BY-SA 2.5, code examples CC0.
