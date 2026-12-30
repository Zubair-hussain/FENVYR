# `font` CSS property: Syntax

```css
/* font-size font-family */
font: 1.2em sans-serif;

/* font-size/line-height font-family */
font: 1.2em/2 "Fira Sans", sans-serif;

/* font-style font-weight font-size font-family */
font: italic bold 1.2em monospace;

/* font-width font-variant font-size font-family */
font: ultra-condensed small-caps 1.2em Montserrat, Helvetica, sans-serif;

/* system font */
font: caption;
```

### Values

The value is either a shorthand specifying the various font-related properties or a single `<system-font-family-name>` keyword:

- `<'font-style'>` (optional)
  - : See the `font-style` CSS property. Defaults to `normal`.
- `<font-variant-css2>` (optional)
  - : Either the `normal` or `small-caps` value of the `font-variant` property. Defaults to `normal`.
- `<'font-weight'>` (optional)
  - : See the `font-weight` CSS property. Defaults to `normal`.
- `<font-width-css3>` (optional)
  - : The keywords supported by the `font-width` CSS property. Defaults to `normal`.
- `<'font-size'>`
  - : See the `font-size` CSS property.
- `<'line-height'>` (optional)
  - : See the `line-height` CSS property. Defaults to `normal`.
- `<'font-family'>`
  - : See the `font-family` CSS property. Must be the last value.

- `<system-font-family-name>`
  - : A single keyword representing a system font, including:
    - `caption`
      - : The system font used for captioned controls (buttons, drop-downs, etc.).
    - `icon`
      - : The system font used to label icons.
    - `menu`
      - : The system font used in menus (e.g., dropdown menus and menu lists).
    - `message-box`
      - : The system font used in dialog boxes.
    - `small-caption`
      - : The system font used for labeling small controls.
    - `status-bar`
      - : The system font used in window status bars.

    There are several non-standard values implemented with prefixes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/font. Licence: CC BY-SA 2.5, code examples CC0.
