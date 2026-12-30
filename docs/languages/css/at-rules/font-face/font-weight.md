# `font-weight` CSS at-rule descriptor

The **`font-weight`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) `@font-face` descriptor enables authors to specify a single font weight, or a range of font weights, for the font specified in a `@font-face` at-rule. This is then used by the browser to select the appropriate font when a CSS rule sets a desired [font weight](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-weight).

Typically, a developer will want to use fonts from a single font family in a range of different weights. With traditional, or _static_ fonts, a single font file contains characters from a font family in a specific weight and style: for example, "Helvetica bold italic". To enable displaying light, regular, bold, or extra-bold fonts when the `font-weight` property calls a specific weight, you can define multiple `@font-face` at-rules for the same family (all with the same `font-family` descriptor value), one for each weight or range of weights.

To declare the font to be used for a range of font weights, declare a space-separated pair of font-weight values as the value for the `font-weight` descriptor. When CSS rules set a font weight by setting the `font-weight` property or the `font` shorthand property, the appropriate font will then be used.

For example, if the descriptor is `font-weight: 400 600;`, when the property is `font-weight: 450` or `font-weight: 550`, that font will be used for that font-family.
Whether the font is a static or a [variable font](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Fonts/Variable_fonts), the font matching the range will be used. In this case, if the font is a static font, `450` and `550` will appear the same. If the font is a variable font, the latter will be bolder.

The descriptor is the same for all fonts, but the range you'll set for a variable font will generally be greater, possibly even `1 1000` to use the same font for all font weight property values.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@font-face/font-weight. Licence: CC BY-SA 2.5, code examples CC0.
