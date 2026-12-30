# `color-mix()` CSS function: Description

The `color-mix()` function enables mixing one or more `&lt;color&gt;` values of any type, in a specific ratio, in a given colorspace, using either a shorter or longer hue interpolation method. Browsers support a plethora of color spaces; the `color-mix()` function enables a wide range of colors to be mixed, not limited to the sRGB color space.

This demo allows you to select two colors, `color-one` and `color-two`, and mix them, optionally setting each color's percentage, the color space in which the colors are mixed, and the interpolation method. The source colors are shown on the outside, and the mixed color is shown in the middle. You can change colors by clicking on them and choosing a new color using the resulting color picker. Change the percentage values of each color using the sliders. Change the color space via the drop-down menu.

### Choosing a color space

Choosing the correct color space is important for producing desired results. Given the same colors to mix, different color spaces may be more appropriate depending on the interpolation use case.

- If the result of physically mixing colored lights is desired, the CIE XYZ or srgb-linear color space is appropriate, because they are linear in light intensity.
- If colors need to be evenly spaced perceptually (such as in a gradient), the Oklab (and older Lab) color spaces are appropriate, because they are designed to be perceptually uniform.
- If avoiding graying out in color mixing is desired, i.e., maximizing chroma throughout the transition, the Oklch (and older LCH) color spaces work well.
- Only use sRGB if you need to match the behavior of a specific device or software that uses sRGB. The sRGB color space is neither linear-light nor perceptually uniform, and produces poorer results such as overly dark or grayish mixes.

### Color interpolation method

The `&lt;color-interpolation-method&gt;` specifies what interpolation method should be used to mix the colors. It consists of the `in` keyword and the color space the colors should be mixed in.
The color space must be one of the available color spaces listed in the [formal syntax](#formal_syntax). Depending on the color space used, you can optionally direct the hue to be mixed along a longer or shorter path.

The [`<rectangular-color-space>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color-interpolation-method#rectangular-color-space) category includes [`srgb`](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#srgb), [`srgb-linear`](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#srgb-linear), [`display-p3`](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#display-p3), [`a98-rgb`](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#a98-rgb), [`prophoto-rgb`](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#prophoto-rgb), [`rec2020`](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#rec2020), [`lab`](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#cielab_color_spaces), [`oklab`](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#oklab), [`xyz`](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#xyz_color_spaces), [`xyz-d50`](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#xyz), and [`xyz-d65`](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#xyz-d50).

The `<polar-color-space>` category includes [`hsl`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/hsl), [`hwb`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/hwb), [`lch`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/lch), and [`oklch`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/oklch). With these you can optionally follow the color space name with a `&lt;hue-interpolation-method&gt;`. This value defaults to `shorter hue`, but can also be set to `longer hue`, `increasing hue`, or `decreasing hue`.

### Default color space and interpolation method

When mixing colors without specifying a color space, the `oklab` color space is used.

The following two declarations are equivalent:

```css
background-color: color-mix(red, blue);
background-color: color-mix(in oklab, red, blue);
```

When using a polar color space such as `oklch`, the hue interpolation method defaults to `shorter hue`. The following two declarations are equivalent:

```css
background-color: color-mix(in oklch, red, blue);
background-color: color-mix(in oklch shorter hue, red, blue);
```

### Color percentages

Each color can be declared with a `<percentage>` value between `0%` and `100%`, which specifies the amount of the corresponding color to mix. The percentages are normalized if the total value of the declared percentages does not equal `100%`.

When two colors are being mixed, the two color percentages (we'll refer to them as `p1` and `p2`) are normalized as follows:

- If both `p1` and `p2` are omitted, then `p1 = p2 = 50%`.
- If `p1` is omitted, then `p1 = 100% - p2`.
- If `p2` is omitted, then `p2 = 100% - p1`.
- If `p1 = p2 = 0%`, the function is invalid.
- If `p1 + p2 ≠ 100%`, then `p1' = p1 / (p1 + p2)` and `p2' = p2 / (p1 + p2)`, where `p1'` and `p2'` are the normalization results.
  - If `p1 + p2 < 100%`, then an alpha multiplier of `p1 + p2` is applied to the resulting color. This is similar to mixing in [`transparent`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/named-color#transparent), with percentage `pt = 100% - p1 - p2`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/color_value/color-mix. Licence: CC BY-SA 2.5, code examples CC0.
