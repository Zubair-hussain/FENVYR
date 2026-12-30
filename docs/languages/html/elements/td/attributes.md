# `<td>` HTML table data cell element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `colspan`
  - : Contains a non-negative integer value that indicates how many columns the data cell spans or extends. The default value is `1`. Values higher than `1000` are clipped to `1000`.
- `headers`
  - : Contains a list of space-separated strings, each corresponding to the `id` attribute of the `<th>` elements that provide headings for this table cell.
- `rowspan`
  - : Contains a non-negative integer value that indicates for how many rows the data cell spans or extends. The default value is `1`; if its value is set to `0`, it extends until the end of the table grouping section (`<thead>`, `<tbody>`, `<tfoot>`, even if implicitly defined), that the cell belongs to. Values higher than `65534` are clipped to `65534`.

### Deprecated attributes

The following attributes are deprecated and should not be used. They are documented below for reference when updating existing code and for historical interest only.

- `abbr` (deprecated)
  - : Contains a short abbreviated description of the data cell's content. Some user-agents, such as speech readers, may present this description before the content itself. Put the abbreviated content inside the cell and place the (longer) description in the [`title`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/title) attribute, as this attribute is deprecated. Or, preferably, include the content within the data cell, and use CSS to [visually clip overflowing text](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/text-overflow).

- `align` (deprecated)
  - : Specifies the horizontal alignment of the data cell. The possible enumerated values are `left`, `center`, `right`, `justify`, and `char`. When supported, the `char` value aligns the textual content on the character defined in the [`char`](#char) attribute and the offset defined by the [`charoff`](#charoff) attribute. Use the `text-align` CSS property instead, as this attribute is deprecated.

- `axis` (deprecated)
  - : Contains a list of space-separated strings, each corresponding to the `id` attribute of a group of cells that the data cell applies to.

- `bgcolor` (deprecated)
  - : Defines the background color of the data cell. The value is an HTML color; either a [6-digit hexadecimal RGB code](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/hex-color), prefixed by a `#`, or a [color keyword](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/named-color). Other CSS `&lt;color&gt;` values are not supported. Use the `background-color` CSS property instead, as this attribute is deprecated.

- `char` (deprecated)
  - : Does nothing. It was originally intended to specify the alignment of the content to a character of the data cell. Typical values for this include a period (`.`) when attempting to align numbers or monetary values. If [`align`](#align) is not set to `char`, this attribute is ignored.

- `charoff` (deprecated)
  - : Does nothing. It was originally intended to specify the number of characters to offset the data cell content from the alignment character specified by the [`char`](#char) attribute.

- `height` (deprecated)
  - : Defines a recommended data cell height. Use the `height` CSS property instead, as this attribute is deprecated.

- `scope` (deprecated)
  - : Defines the cells that the header (defined in the `<th>`) element relates to. The possible enumerated values are `row`, `col`, `rowgroup`, and `colgroup`. Only use this attribute with the `<th>` element to define the row or column for which it is a header, as this attribute is deprecated for the `<td>` element.

- `valign` (deprecated)
  - : Specifies the vertical alignment of the data cell. The possible enumerated values are `baseline`, `bottom`, `middle`, and `top`. Use the `vertical-align` CSS property instead, as this attribute is deprecated.

- `width` (deprecated)
  - : Defines a recommended data cell width. Use the `width` CSS property instead, as this attribute is deprecated.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/td. Licence: CC BY-SA 2.5, code examples CC0.
