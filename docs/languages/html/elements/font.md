# `<font>` HTML font element

The **`<font>`** [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML) element defines the font size, color and face for its content.

> [!WARNING]
> Do not use this element. Use the CSS [Fonts](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Fonts) properties to style text.

## Attributes

Like all other HTML elements, this element supports the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `color` (deprecated) (not standard)
  - : This attribute sets the text color using either a named color or a color specified in the hexadecimal #RRGGBB format.
- `face` (deprecated) (not standard)
  - : This attribute contains a comma-separated list of one or more font names. The document text in the default style is rendered in the first font face that the client's browser supports. If no font listed is installed on the local system, the browser typically defaults to the proportional or fixed-width font for that system.
- `size` (deprecated) (not standard)
  - : This attribute specifies the font size as either a numeric or relative value. Numeric values range from `1` to `7` with `1` being the smallest and `3` the default. It can be defined using a relative value, like `+2` or `-3`, which sets it relative to `3`, the default value.

## DOM interface

This element implements the `HTMLFontElement` interface.

<!-- ## Technical summary -->

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/font. Licence: CC BY-SA 2.5, code examples CC0.
