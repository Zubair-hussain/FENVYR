# `<table>` HTML table element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

### Deprecated attributes

The following attributes are deprecated and should not be used. They are documented below for reference when updating existing code and for historical interest only.

- `align` (deprecated)
  - : Specifies the horizontal alignment of the table within its parent element. The possible enumerated values are `left`, `center`, and `right`. Use the `margin-inline-start` and `margin-inline-end` CSS properties instead, as this attribute is deprecated.

- `bgcolor` (deprecated)
  - : Defines the background color of the table. The value is an HTML color; either a [6-digit hexadecimal RGB code](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/hex-color), prefixed by a `#`, or a [color keyword](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/named-color). Other CSS `&lt;color&gt;` values are not supported. Use the `background-color` CSS property instead, as this attribute is deprecated.

- `border` (deprecated)
  - : Defines, as a non-negative integer value (in pixels), the size of the frame surrounding the table. If set to `0`, the [`frame`](#frame) attribute is set to void. Use the `border` CSS property instead, as this attribute is deprecated.

- `cellpadding` (deprecated)
  - : Defines the space between the content of a cell and its border. This attribute is obsolete: instead of using it, apply the `padding` CSS property to the `<th>` and `<td>` elements.

- `cellspacing` (deprecated)
  - : Defines the size of the space between two cells. This attribute is obsolete: instead of using it, set the `border-spacing` CSS property on the `<table>` element. Note that this has no effect if the `<table>` element's `border-collapse` CSS property is set to `collapse`.

- `frame` (deprecated)
  - : Defines which side of the frame surrounding the table must be displayed. The possible enumerated values are `void`, `above`, `below`, `hsides`, `vsides`, `lhs`, `rhs`, `box` and `border`. Use the `border-style` and `border-width` CSS properties instead, as this attribute is deprecated.

- `rules` (deprecated)
  - : Defines where rules (borders) are displayed in the table. The possible enumerated values are `none` (default value), `groups` (`<thead>`, `<tbody>`, and `<tfoot>` elements), `rows` (horizontal lines), `cols` (vertical lines), and `all` (border around every cell). Use the `border` CSS property on the appropriate table-related elements, as well as on the `<table>` itself, instead, as this attribute is deprecated.

- `summary` (deprecated)
  - : Defines an alternative text that summarizes the content of the table. Use the `<caption>` element instead, as this attribute is deprecated.

- `width` (deprecated)
  - : Specifies the width of the table. Use the `width` CSS property instead, as this attribute is deprecated.

    > [!NOTE]
    > While no HTML specification includes `height` as a `<table>` attribute, some browsers support a non-standard interpretation of `height`. The unitless value sets a minimum absolute height in pixels. If set as a percent value, the minimum table height will be relative to the parent container's height. Use the `min-height` CSS property instead, as this attribute is deprecated.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/table. Licence: CC BY-SA 2.5, code examples CC0.
