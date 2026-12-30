# `calc-size()` CSS function

> This is experimental.

The **`calc-size()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions) allows you to perform calculations on intrinsic size values such as `auto`, `fit-content`, and `max-content`; this is not supported by the regular `calc()` function.

`calc-size()` return values can also be [interpolated](https://developer.mozilla.org/en-US/docs/Glossary/Interpolation), enabling size keyword values to be used in [animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations) and [transitions](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions). In effect, including `calc-size()` in a property value automatically applies [`interpolate-size: allow-keywords`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/interpolate-size) to the selection.

Note however that `interpolate-size` is inherited, therefore applying it to an element enables interpolation of intrinsic size keywords for every property applied to that element and its children. As a result, `interpolate-size` is the preferred solution for enabling intrinsic size animations. You should only use `calc-size()` to enable intrinsic size animations if they also require calculations.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/calc-size. Licence: CC BY-SA 2.5, code examples CC0.
