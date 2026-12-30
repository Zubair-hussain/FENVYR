# `<position-area>` CSS type: Logical grid keywords

The logical grid keywords specify an area of the position area grid using logical values. With these values, the position and direction are affected by `writing-mode` and `direction` settings on either the element's [containing block](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Containing_block) or, in the case of the `self` keywords, the positioned element itself. There are two types of logical keywords; generic and explicit.

### Generic logical row and column keywords

The generic logical keywords use the same terms for the inline and block directions, with the direction determined by the position of the keyterm within a pair of `<position-area>` values. The first value defines the block direction position and the second value defines the inline value. You can specify one or two keyterms from the following list. Specifying two from this list defines a single specific grid tile. The keyword position or direction is:

- `start`
  - : The start of the grid's block or inline direction, calculated from the containing block's writing mode.

- `end`
  - : The end of the grid's block or inline direction, calculated from the containing block's writing mode.

- `self-start`
  - : The start of the grid's block or inline direction, calculated from the element's own writing mode.

- `self-end`
  - : The end of the grid's block or inline direction, calculated from the element's own writing mode.

- `center`
  - : The center of the grid's block direction (if this keyword is specified first) or inline direction (if this keyword is specified second).

For example, `start end` and `self-start self-end` both describe the position at the start of the block direction and the end of the inline direction. With `writing-mode: horizontal-tb` set, this is the top right of the anchor element, whereas with `writing-mode: vertical-rl` it is the bottom right of the anchor.

#### Generic logical spanning row and column keywords

The generic logical spanning keywords — when combined with a logical row or column keyword — specify a second grid tile for the position area to expand into. When such a combination is set as a `position-area` property value, a selected element is initially placed in the center of the specified row or column, and it then spans in the direction specified in the spanning keyword, spanning two grid tiles:

- `span-start`
  - : Span the center tile and the start tile of the grid row/column, with the direction referring to the writing mode of the element's containing block.

- `span-end`
  - : Span the center tile and the end tile of the grid row/column, with the direction referring to the writing mode of the element's containing block.

- `span-self-start`
  - : Span the center tile and the start tile of the grid row/column for the positioned element's own writing mode.

- `span-self-end`
  - : Span the center tile and the end tile of the grid row/column, calculated from the element's own writing mode.

For example, `start span-end` and `self-start span-self-end` both specify a grid position area that starts in the center of the start block row, and spans across the tiles in that row that sit in the inline center and end columns. With `writing-mode: horizontal-tb` set, this would span over the top center and top right of the anchor, whereas with `writing-mode: vertical-rl` set it would span the element over the right center and bottom right.

### Explicit inline and block logical keywords

The explicit inline and block logical row and column keywords refer explicitly to a block (row) or inline (column) position. You can specify one keyword for the block direction and one for the inline direction to select a single specific grid tile. Unlike with generic logical keyword values, the keyword order doesn't matter. However, declaring two keywords in the same axis invalidates the value.

- `block-start`
  - : The start of the grid's block direction calculated from the containing block's writing mode.

- `block-end`
  - : The end of the grid's block direction calculated from the containing block's writing mode.

- `inline-start`
  - : The start of the grid's inline direction calculated from the containing block's writing mode.

- `inline-end`
  - : The end of the grid's inline direction calculated from the containing block's writing mode.

For example, `block-start inline-end` specifies the tile at the start of the block direction and the end of the inline direction. With `writing-mode: horizontal-tb` set, this would be the tile at the top-right of the anchor, whereas with `writing-mode: vertical-rl` set this would be the tile at the bottom-right.

> [!NOTE]
> The specification defines `self` equivalents of these keywords — `block-self-start`, `block-self-end`, `inline-self-start`, and `inline-self-end`. However, these are not currently supported in any browser.

#### Explicit inline and block logical spanning keywords

The explicit logical spanning keywords — when combined with a logical row or column keyword — specify a second grid tile for the position area to expand into. When such a combination is set as a `position-area` property value, a selected element is initially placed in the center of the specified row or column, based on the containing block's writing mode, and it then spans in the direction specified in the spanning keyword, spanning two grid tiles:

- `span-block-start`
  - : Span the center tile and the block-start tile of the specified inline column.

- `span-block-end`
  - : Span the center tile and the block-end tile of the specified inline column.

- `span-inline-start`
  - : Span the center tile and the inline-start tile of the specified block row.

- `span-inline-end`
  - : Span the center tile and the inline-end tile of the specified block row.

For example, `block-end span-inline-start` selects the center tile of the end block row and spans across the tiles in that row that sit in the inline center and start columns. With `writing-mode: horizontal-tb` set, this would span the bottom-center and bottom-left grid tiles, whereas with `writing-mode: vertical-rl` set it would span the left-center and top-left grid tiles.

> [!NOTE]
> The specification defines `self` equivalents of these keywords, for example — `span-self-block-start`, `span-self-block-end`, `span-self-inline-start`, and `span-self-inline-end`. However, these are not currently supported in any browser.

> [!NOTE]
> Trying to pair a row or column keyword with an inappropriate spanning keyword will result in an invalid property value. For example, `block-end span-block-end` is invalid — you can't select the center block-end row and then try to span one tile further past the block end direction.

### Logical grid keyword defaults

If only a single logical `<position-area>` keyword is specified, the other value is implied as follows:

- `start`, `end`, `self-start`, or `self-end`
  - : The other value defaults to the same as the first value, selecting the grid cell at the start row and column, or the end row and column.

- `span-start`, `span-self-start`, `span-end`, `span-self-end`
  - : The other value defaults to the same as the first value. For example, `span-start` is equivalent to `span-start span-start`.

- `block-start`, `block-end`, `inline-start`, `inline-end`
  - : The other value defaults to [`span-all`](#span-all_2), spanning all three tiles of the column or row set. For example, `block-start` is equivalent to `block-start span-all`.

- `span-block-start`, `span-block-end`, `span-inline-start`, `span-inline-end`
  - : The other value defaults to [`span-all`](#span-all_2). For example, `span-inline-start` is equivalent to `span-inline-start span-all`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/position-area_value. Licence: CC BY-SA 2.5, code examples CC0.
