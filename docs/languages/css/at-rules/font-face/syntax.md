# `@font-face` CSS at-rule: Syntax

```css
@font-face {
  font-family: "Trickster";
  src:
    local("Trickster"),
    url("trickster-COLRv1.woff2") format("woff2") tech(color-COLRv1),
    url("trickster-outline.woff2") format("woff2");
}
```

### Descriptors

- `ascent-override`
  - : Defines the ascent metric for the font.
- `descent-override`
  - : Defines the descent metric for the font.
- `font-display`
  - : Determines how a font face is displayed based on whether and when it is downloaded and ready to use.
- `font-family`
  - : Specifies a name that will be used as the font face value for font properties. A `font-family` name is required for the `@font-face` rule to be valid.
- `font-stretch`
  - : A `font-stretch` value. Accepts two values to specify a range that is supported by a font face, for example `font-stretch: 50% 200%;`
- `font-style`
  - : A `font-style` value. Accepts two values to specify a range that is supported by a font face, for example `font-style: oblique 20deg 50deg;`
- `font-weight`
  - : A `font-weight` value. Accepts two values to specify a range that is supported by a font face, for example `font-weight: 100 400;`
- `font-feature-settings`
  - : Allows control over advanced typographic features in OpenType fonts.
- `font-variation-settings`
  - : Allows low-level control over OpenType or TrueType font variations, by specifying the four-letter axis names of the features to vary, along with their variation values.
- `font-width`
  - : Allows authors to specify a normal, condensed, or expanded face for the specified fonts.
- `line-gap-override`
  - : Defines the line gap metric for the font.
- `size-adjust`
  - : Defines a multiplier for glyph outlines and metrics associated with this font. This makes it easier to harmonize the designs of various fonts when rendered at the same font size.
- `src`
  - : Specifies references to font resources including hints about the font format and technology. A `src` is required for the `@font-face` rule to be valid.
- `unicode-range`
  - : The range of Unicode code points to be used from the font.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@font-face. Licence: CC BY-SA 2.5, code examples CC0.
