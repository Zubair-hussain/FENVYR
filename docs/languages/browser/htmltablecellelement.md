# HTMLTableCellElement

The **`HTMLTableCellElement`** interface provides special properties and methods (beyond the regular `HTMLElement` interface it also has available to it by inheritance) for manipulating the layout and presentation of table cells, either header cells (`<th>`) or data cells (`<td>`), in an HTML document.

## Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLTableCellElement.abbr`
  - : A string that can be used on `<th>` elements (not on `<td>`), specifying an alternative label for the header cell. This alternate label can be used in other contexts, such as when describing the headers that apply to a data cell. This is used to offer a shorter term for use by screen readers in particular; and is a valuable accessibility tool. Usually, the value of `abbr` is an abbreviation or acronym, but can be any text that's appropriate contextually.
- `HTMLTableCellElement.cellIndex` (read-only)
  - : A number representing the cell's position in the `cells` collection of the `<tr>` the cell is contained within. If the cell doesn't belong to a `<tr>`, it returns `-1`.
- `HTMLTableCellElement.colSpan`
  - : A positive number indicating the number of columns this cell must span; this lets the cell occupy space across multiple columns of the table. It reflects the [`colspan`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#colspan) attribute.
- `HTMLTableCellElement.headers`
  - : A `DOMTokenList` describing a list of `id` of `<th>` elements that represent headers associated with the cell. It reflects the [`headers`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#headers) attribute.
- `HTMLTableCellElement.rowSpan`
  - : A positive number indicating the number of rows this cell must span; this lets a cell occupy space across multiple rows of the table. It reflects the [`rowspan`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#rowspan) attribute.
- `HTMLTableCellElement.scope`
  - : A string indicating the scope of a `<th>` cell. Possible values for `scope` are: `col`, `colgroup`, `row`, `rowgroup`, or the empty string (`""`).

### Deprecated properties

> [!WARNING]
> These properties have been deprecated and should no longer be used. They are documented primarily to help understand older code bases.

- `HTMLTableCellElement.align` (deprecated)
  - : A string containing the value of the [`align`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#align) attribute, if present, or empty string if not set. It can be used to set the alignment of the element's contents to the surrounding context of `"left"`, `"right"`, and `"center"`. Use the CSS `text-align` property instead.
- `HTMLTableCellElement.axis` (deprecated)
  - : A string containing a name grouping cells in virtual. It reflects the obsolete [`axis`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#axis) attribute.
- `HTMLTableCellElement.bgColor` (deprecated)
  - : A string containing the background color of the cells. It reflects the obsolete [`bgColor`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#bgcolor) attribute.
- `HTMLTableCellElement.ch` (deprecated)
  - : A string containing one single character. This character is the one to align all the cells of a column on. It reflects the [`char`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#char) and defaults to the decimal points associated with the language, e.g., `'.'` for English, or `','` for French. This property was optional and was not very well supported.
- `HTMLTableCellElement.chOff` (deprecated)
  - : A string containing an integer indicating how many characters must be left at the right (for left-to-right scripts; or at the left for right-to-left scripts) of the character defined by `HTMLTableCellElement.ch`. This property was optional and was not very well supported.
- `HTMLTableCellElement.height` (deprecated)
  - : A string containing a length of pixel of the hinted height of the cell. It reflects the obsolete [`height`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#height) attribute.
- `HTMLTableCellElement.noWrap` (deprecated)
  - : A boolean value reflecting the `nowrap` attribute and indicating if cell content can be broken into several lines.
- `HTMLTableCellElement.vAlign` (deprecated)
  - : A string representing an enumerated value indicating how the content of the cell must be vertically aligned. It reflects the [`valign`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#valign) attribute and can have one of the following values: `"top"`, `"middle"`, `"bottom"`, or `"baseline"`. Use the CSS `vertical-align` property instead.
- `HTMLTableCellElement.width` (deprecated)
  - : A string specifying the number of pixels wide the cell should be drawn, if possible. This property reflects the also obsolete [`width`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#width) attribute. Use the CSS `width` property instead.

## Instance methods

_No specific method; inherits methods from its parent, `HTMLElement`_.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLTableCellElement. Licence: CC BY-SA 2.5, code examples CC0.
