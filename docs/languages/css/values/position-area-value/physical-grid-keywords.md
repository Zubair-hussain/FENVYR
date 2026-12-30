# `<position-area>` CSS type: Physical grid keywords

The physical grid keywords specify a cell or section of the `position-area` grid using physical values. These values are not affected by `writing-mode` or `direction` settings.

With physical row and column keywords, you can specify one keyword from each of the two lists below to select a single specific grid tile:

- `top`, `center`, or `bottom`: The top, center, or bottom row of the grid.
- `left`, `center`, or `right`: The left-hand, center, or right-hand column of the grid.

For example, `top left` selects the top left tile, while `center right` selects the center tile of the right-hand column.

### Physical spanning grid keywords

The physical spanning keywords — when combined with a physical row or column keyword — specify a second grid tile for the position area to expand into. When such a combination is set as a `position-area` property value, a selected element is initially placed in the center of the specified row or column; it then spans in the direction specified in the spanning keyword, spanning two grid tiles:

- `span-left`
  - : Span the center column and the left-hand column of the grid.

- `span-right`
  - : Span the center column and the right-hand column of the grid.

- `span-top`
  - : Span the center row and the top row of the grid.

- `span-bottom`
  - : Span the center row and the bottom row of the grid.

- `span-all`
  - : Valid with all the keyword types, spans the cell listed as well as the adjacent cells in the same row or column. See [`span-all`](#span-all_2) below.

For example, `top span-left` spans the top-center and top-left grid cells.

> [!NOTE]
> Trying to pair a row or column keyword with an inappropriate spanning keyword will result in an invalid value. For example, `right span-right` is invalid — you can't select the center-right grid tile and then try to span further to the right.

### Physical grid keyword defaults

If only a single physical keyword is specified in the `position-area` value, the other value is implied as follows:

- `left`, `right`, `top`, or `bottom`
  - : The other value defaults to [`span-all`](#span-all_2), causing the element to span all three tiles of the column or row it was initially placed in. For example, `left` is equivalent to `left span-all`.

- `span-left`, `span-right`, `span-top`, or `span-bottom`
  - : The other value defaults to [`span-all`](#span-all_2). For example, `span-left` is equivalent to `span-left span-all`.

- `center` or `span-all`
  - : The other value defaults to the same as the first value. For example, `center` is equivalent to `center center` and `span-all` is equivalent to `span-all span-all`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/position-area_value. Licence: CC BY-SA 2.5, code examples CC0.
