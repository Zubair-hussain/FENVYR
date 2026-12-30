# `<input type="color">` HTML attribute value: Additional attributes

In addition to the [global attribute](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes) and the [input attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#attributes) common to all `<input>` elements, the `color` input also supports the following attributes:

- `alpha` (experimental)
  - : A [boolean](https://developer.mozilla.org/en-US/docs/Glossary/Boolean/HTML) attribute, if present, indicates the color's alpha component can be manipulated by the end user and does not have to be fully opaque.

- `colorspace` (experimental)
  - : Defines the color space for the color and hints at the desired user interface for the color picker widget. Possible enumerated values are:
    - `"limited-srgb"`: The color is in the sRGB color space. This includes `rgb()`, `hsl()`, `hwb()`, and `hex-color` values. The color value is limited to 8-bits per `r`, `g`, and `b` component. This is the default.
    - `"display-p3"`: The [Display P3 color space](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#display-p3), e.g., `color(display-p3 1.84 -0.19 0.72 / 0.6)`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/color. Licence: CC BY-SA 2.5, code examples CC0.
