# `hwb()` CSS function: Description

This color function in the [`sRGB` color space](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#srgb) is defined by a `hue` angle value, a whiteness value, a blackness value, and, optionally, an alpha value representing the color's transparency.

The angles corresponding to particular hues differ across the sRGB (used by `hsl()` and `hwb()`), CIELAB (used by `lch()`), and Oklab (used by `oklch()`) color spaces. `hwb()` is in the same color space as `hsl()`, and therefore has the same hue color angles. See the `hue` reference page for more detail and examples, or try changing the hues on the [color picker](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Colors#colors_in_action) to see it in action.

An `hwb()` color is fully saturated when its whiteness (`W`) and blackness (`B`) values are both `0`. For any hue value `H`, `hwb(H 0% 0%)` is the same color as `hsl(H 100% 50%)`. Increasing the whiteness value lightens the color. Increasing the blackness darkens the color.

When both the blackness and whiteness are greater than 0, the color gets muted, tending towards gray. When the amount of whiteness and blackness added in are equal to or greater than 100% — in other words, if `W + B >= 100%`, the color function defines a shade of gray. When the sum of both values is greater than 100% (`W + B > 100%`), the whiteness and blackness values of the gray color are effectively normalized as `W / (W + B)` and `B / (W + B)`, respectively.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/color_value/hwb. Licence: CC BY-SA 2.5, code examples CC0.
