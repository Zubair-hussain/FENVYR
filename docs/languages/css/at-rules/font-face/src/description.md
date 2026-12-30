# `src` CSS at-rule descriptor: Description

The value of this descriptor is a prioritized, comma-separated list of external references or locally-installed font face names, where each resource is specified using `url()` or `local()`.
When a font is needed, the user agent iterates over the set of references listed using the first one it can successfully activate.
Fonts containing invalid data or local font faces that are not found are ignored and the user agent loads the next font in the list.

If multiple `src` descriptors are set, only the last declared rule that is able to load a resource is applied.
If the last `src` descriptor can load a resource and doesn't include a `local()` font, the browser may download external font files and ignore the local version even if there is one available on the device.

> [!NOTE]
> Values within descriptors that the browser considers invalid are ignored.
> Some browsers will ignore the whole descriptor if any item is invalid, even if only one item is invalid.
> This may affect design of fallbacks.
> See [Browser compatibility](#browser_compatibility) for more information.

As with other URLs in CSS, the URL may be relative, in which case it is resolved relative to the location of the style sheet containing the `@font-face` rule. In the case of SVG fonts, the URL points to an element within a document containing SVG font definitions. If the element reference is omitted, a reference to the first defined font is implied. Similarly, font container formats that can contain more than one font load only one of the fonts for a given `@font-face` rule. Fragment identifiers are used to indicate which font to load. If a container format lacks a defined fragment identifier scheme, a 1-based indexing scheme (e.g., "font-collection#1" for the first font, "font-collection#2" for the second font, etc.) is used.

If the font file is a container for multiple fonts, a fragment identifier is included to indicate the sub-font that should be used, as shown below:

```css
@font-face {
  font-family: "WhichFont";
  /* WhichFont is the PostScript name of a font in the font file */
  src: url("collection.otc#WhichFont");
}
@font-face {
  font-family: "WhichFont-svg";
  /* WhichFont is the element id of a font in the SVG Font file */
  src: url("fonts.svg#WhichFont");
}
```

### Font formats

The following table shows the valid font keywords and their corresponding font formats.
To check if a font format is supported by a browser within CSS, use the `@supports` rule.

| Keyword             | Font Format           | Common extensions |
| ------------------- | --------------------- | ----------------- |
| `collection`        | OpenType Collection   | .otc, .ttc        |
| `embedded-opentype` | Embedded OpenType     | .eot              |
| `opentype`          | OpenType              | .otf, .ttf        |
| `svg`               | SVG Font (deprecated) | .svg, .svgz       |
| `truetype`          | TrueType              | .ttf              |
| `woff`              | WOFF 1.0              | .woff             |
| `woff2`             | WOFF 2.0              | .woff2            |

> [!NOTE]
>
> - `format(svg)` stands for [SVG fonts](https://developer.mozilla.org/en-US/docs/Web/SVG/Tutorials/SVG_from_scratch/Using_fonts), and `tech(color-SVG)` stands for [OpenType fonts with SVG table](https://learn.microsoft.com/en-us/typography/opentype/spec/svg) (also called OpenType-SVG color fonts), which are completely different.
> - The `opentype` and `truetype` values are equivalent whether the font file uses cubic bezier curves (within CFF/CFF2 table) or quadratic bezier curves (within glyph table).

Older non-normalized `format()` values have the following equivalent syntax; provided as a string enclosed in quotes for backward-compatibility reasons:

| Old syntax                      | Equivalent syntax                   |
| ------------------------------- | ----------------------------------- |
| `format("woff2-variations")`    | `format(woff2) tech(variations)`    |
| `format("woff-variations")`     | `format(woff) tech(variations)`     |
| `format("opentype-variations")` | `format(opentype) tech(variations)` |
| `format("truetype-variations")` | `format(truetype) tech(variations)` |

### Font technologies

The following table shows valid values for the `tech()` descriptor and their corresponding font technologies.
To check if a font technology is supported by a browser within CSS, use the `@supports` at-rule.

| Keyword             | Description                                                                                   |
| :------------------ | :-------------------------------------------------------------------------------------------- |
| `color-cbdt`        | Color bitmap data tables                                                                      |
| `color-colrv0`      | Multi-colored glyphs via COLR version 0 table                                                 |
| `color-colrv1`      | Multi-colored glyphs via COLR version 1 table                                                 |
| `color-sbix`        | Standard bitmap graphics tables                                                               |
| `color-svg`         | SVG multi-colored tables                                                                      |
| `features-aat`      | TrueType `morx` and `kerx` tables                                                             |
| `features-graphite` | Graphite features, namely `Silf`, `Glat`, `Gloc`, `Feat`, and `Sill` tables                   |
| `features-opentype` | OpenType `GSUB` and `GPOS` tables                                                             |
| `incremental`       | Incremental font loading                                                                      |
| `palettes`          | Font palettes by means of `font-palette` to select one of many color palettes in the font     |
| `variations`        | Font variations in TrueType and OpenType fonts to control the font axis, weight, glyphs, etc. |

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@font-face/src. Licence: CC BY-SA 2.5, code examples CC0.
