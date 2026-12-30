# CSS font loading

The **CSS font loading** module describes events and interfaces used for dynamically loading font resources.

## Reference

### Interfaces

- `fontFace` interface
  - [`FontFace()`](https://developer.mozilla.org/en-US/docs/Web/API/FontFace/FontFace) constructor
  - `fontFace.family` property
  - `fontFace.style` property
  - `fontFace.weight` property
  - `fontFace.stretch` property
  - `fontFace.unicodeRange` property
  - `fontFace.variant` property
  - `fontFace.featureSettings` property
  - `fontFace.variationSettings` property
  - `fontFace.display` property
  - `fontFace.ascentOverride` property
  - `fontFace.descentOverride` property
  - `fontFace.lineGapOverride` property
  - `fontFace.sizeAdjust` property
  - `fontFace.load()` method (returns a promise)
- `fontFaceSet` interface
- `fontFaceSetLoadEvent` event

## Guides

- [CSS font loading API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Font_Loading_API)
  - : Overview of the CSS Font Loading API, which provide events and interfaces for dynamically loading font resources.

## Related concepts

- CSS `@font-face` at-rule
- CSS `@font-feature-values` at-rule
- `CSSFontFaceRule` interface
- Document `fonts` property (returns the `FontFaceSet` object instance)
- WorkerGlobalScope `fonts` property (returns the `FontFaceSet` object instance)
- JavaScript `Promise` object

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Font_loading. Licence: CC BY-SA 2.5, code examples CC0.
