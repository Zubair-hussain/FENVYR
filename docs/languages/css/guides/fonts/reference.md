# CSS fonts: Reference

### Properties

- `font` shorthand
- `font-family`
- `font-feature-settings`
- `font-kerning`
- `font-language-override`
- `font-optical-sizing`
- `font-palette`
- `font-size`
- `font-size-adjust`
- `font-width` and its legacy alias `font-stretch`
- `font-style`
- `font-weight`

- `font-synthesis` shorthand
- `font-synthesis-position`
- `font-synthesis-small-caps`
- `font-synthesis-style`
- `font-synthesis-weight`

- `font-variant` shorthand
- `font-variant-alternates`
- `font-variant-caps`
- `font-variant-east-asian`
- `font-variant-emoji`
- `font-variant-ligatures`
- `font-variant-numeric`
- `font-variant-position`
- `font-variation-settings`

### At-rules and descriptors

- At-rule: `@font-face`
  - : Descriptors:
    - `ascent-override`
    - `descent-override`
    - `font-display`
    - `font-family`
    - `font-feature-settings`
    - `font-width` and its legacy alias `font-stretch`
    - `font-style`
    - `font-variation-settings`
    - `font-weight`
    - `line-gap-override`
    - `size-adjust`
    - `src`
    - `unicode-range`

The CSS fonts module also defines the `font-language-override`, `font-named-instance`, `font-size`, `subscript-position-override`, `subscript-size-override`, `superscript-position-override`, and `superscript-size-override` descriptors. Currently, no browsers support these features.

- At-rule: `@font-feature-values`

The CSS fonts module also defines the `font-display` descriptor. Currently, no browsers support this feature.

- At-rule: `@font-palette-values`
  - : Descriptors:
    - `base-palette`
    - `font-family`
    - `override-colors`

### Functions

The CSS fonts module defines the `generic()` function. Currently, no browsers support this feature.

### Data types

`font-size` types:

- `absolute-size`
- `relative-size`

`font-family` type:

- `generic-family`

`font-feature-settings` type:

- [`<feature-tag-value>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-feature-settings#values)

`font-format` type:

- [`<font-format>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports#font-format)

`font-stretch` type:

- [`<font-stretch-css3>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-stretch#values)

`font-tech` types:

- [`<color-font-tech>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports#font-tech)
- [`<font-features-tech>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports#font-tech)
- [`<font-tech>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports#font-tech)

`font-variant` types:

- [`<font-variant-css2>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant)
- [`<east-asian-variant-values>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant#values)
- [`<east-asian-width-values>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant#values)

`font-variant-ligatures` types:

- [`<common-lig-values>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant-ligatures#values)
- [`<contextual-alt-values>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant-ligatures#values)
- [`<discretionary-lig-values>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant-ligatures#values)
- [`<historical-lig-values>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant-ligatures#values)

`font-variant-numeric` types:

- [`<numeric-figure-values>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant-numeric#values)
- [`<numeric-fraction-values>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant-numeric#values)
- [`<numeric-spacing-values>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant-numeric#values)

`font-weight` type:

- [`<font-weight-absolute>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-weight#values)

### Interfaces

- `CSSFontFaceRule`
- `CSSFontFeatureValuesRule`
- `CSSFontPaletteValuesRule`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Fonts. Licence: CC BY-SA 2.5, code examples CC0.
