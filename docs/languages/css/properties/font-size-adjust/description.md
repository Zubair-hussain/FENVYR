# `font-size-adjust` CSS property: Description

The `font-size-adjust` property adjusts the size of a font to match a chosen font metric, such as the height of lowercase letters, to a specified proportion of the `font-size`. The adjustment is applied to each font used to render text, not only to fallback fonts.

Setting a `<number>` adjusts the font size based on the default or stated `<font-metric>`. For example, when set to `ex-height`, the `<number>` value adjusts the selected font size so the height of its `x` glyph is the specified multiple of the font size. This value should generally match the aspect value (ratio of x-height to font size) of the first-choice font. This means that the first-choice font, when available, will display consistently across browsers. Selecting a different value also scales the first-choice font, but in this case, you should prefer to change the `font-size` instead.

> [!NOTE]
> If the specified `<font-metric>` has been overridden in `@font-face`, e.g., by using the [`size-adjust`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@font-face/size-adjust) descriptor, then the overridden metric will be used in the `font-size-adjust` calculation. This means that when `font-size-adjust` and `size-adjust` are applied together, `size-adjust` does not have any effect.

> [!NOTE]
> Font metrics like x-height and cap height can vary between font faces (such as bold or italic variants) within the same `font-family`. When `font-size-adjust` uses `from-font` or a fixed value, the metrics of each font face are adjusted independently, regardless of the relative differences between font faces in the same font family.

The adjusted font size is calculated using the formula `u  =  ( m / m′ ) s`, where:

- `m` is the desired ratio specified by `<number>` or obtained using `from-font`.
- `m′` is the ratio of the chosen metric to the font size in the font being adjusted.
- `s` is the value of the `font-size` property.
- `u` is the new, adjusted font size.

Consider this example to see how the adjusted font size is calculated. A first-choice font has a `font-size` of `12px` (`s`), and the ratio of `cap-height` to font size is `0.20` (`m`). The `cap-height` to font size ratio in the fallback font is `0.15` (`m′`). The `font-size-adjust` value has been specified as `cap-height 0.20`. If the primary font is unavailable, the adjusted font size of the fallback font will be calculated to be `16px` (`(0.20 / 0.15) * 12`). This will ensure that the `cap-height` of the fallback font is similar to that of the first-choice font when displayed.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/font-size-adjust. Licence: CC BY-SA 2.5, code examples CC0.
