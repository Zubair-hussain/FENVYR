# `<col>` HTML table column element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `span`
  - : Specifies the number of consecutive columns the `<col>` element spans. The value must be a positive integer greater than zero. If not present, its default value is `1`.

### Deprecated attributes

The following attributes are deprecated and should not be used. They are documented below for reference when updating existing code and for historical interest only.

- `align` (deprecated)
  - : Specifies the horizontal alignment of each column cell. The possible enumerated values are `left`, `center`, `right`, `justify`, and `char`. When supported, the `char` value aligns the textual content on the character defined in the [`char`](#char) attribute and on offset defined by the [`charoff`](#charoff) attribute. Note that this attribute overrides the specified [`align`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/colgroup#align) of its `<colgroup>` parent element. Use the `text-align` CSS property on the `<td>` and `<th>` elements instead, as this attribute is deprecated.

    > [!NOTE]
    > Setting `text-align` on the `<col>` element has no effect as `<col>` has no descendants, and therefore no elements inherit from it.
    >
    > If the table does not use a [`colspan`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#colspan) attribute, use the `td:nth-of-type(an+b)` CSS selector. Set `a` to zero and `b` to the position of the column in the table, e.g., `td:nth-of-type(2) { text-align: right; }` to right-align the second column cells.
    >
    > If the table does use a [`colspan`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#colspan) attribute, the effect can be achieved by combining adequate CSS attribute selectors like `[colspan=n]`, though this is not trivial.

- `bgcolor` (deprecated)
  - : Defines the background color of each column cell. The value is an HTML color; either a [6-digit hexadecimal RGB code](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/hex-color), prefixed by a `#`, or a [color keyword](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/named-color). Other CSS `&lt;color&gt;` values are not supported. Use the `background-color` CSS property instead, as this attribute is deprecated.

- `char` (deprecated)
  - : Does nothing. It was originally intended to specify the alignment of the content to a character of each column cell. Typical values for this include a period (`.`) when attempting to align numbers or monetary values. If [`align`](#align) is not set to `char`, this attribute is ignored, though it will still override the specified [`char`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/colgroup#char) of its `<colgroup>` parent element.

- `charoff` (deprecated)
  - : Does nothing. It was originally intended to specify the number of characters to offset the column cell content from the alignment character specified by the [`char`](#char) attribute.

- `valign` (deprecated)
  - : Specifies the vertical alignment of each column cell. The possible enumerated values are `baseline`, `bottom`, `middle`, and `top`. Note that this attribute overrides the specified [`valign`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/colgroup#valign) of its `<colgroup>` parent element. Use the `vertical-align` CSS property on the `<td>` and `<th>` elements instead, as this attribute is deprecated.

    > [!NOTE]
    > Setting `vertical-align` on the `<col>` element has no effect as `<col>` has no descendants, and therefore no elements inherit from it.
    >
    > If the table does not use a [`colspan`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#colspan) attribute, use the `td:nth-of-type(an+b)` CSS selector. Set `a` to zero and `b` to the position of the column in the table, e.g., `td:nth-of-type(2) { vertical-align: middle; }` to center the second column cells vertically.
    >
    > If the table does use a [`colspan`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/td#colspan) attribute, the effect can be achieved by combining adequate CSS attribute selectors like `[colspan=n]`, though this is not trivial.

- `width` (deprecated)
  - : Specifies a default width for each column. In addition to the standard pixel and percentage values, this attribute can take the special form `0*`, which means that the width of each column spanned should be the minimum width necessary to hold the column's contents. Relative widths such as `5*` can also be used. Note that this attribute overrides the specified [`width`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/colgroup#width) of its `<colgroup>` parent element. Use the `width` CSS property instead, as this attribute is deprecated.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/col. Licence: CC BY-SA 2.5, code examples CC0.
