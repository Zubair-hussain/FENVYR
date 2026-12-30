# `<canvas>` HTML graphics canvas element: Attributes

This element's attributes include the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `height`
  - : The height of the coordinate space in CSS pixels. Defaults to 150.
- `moz-opaque` (not standard) (deprecated)
  - : Lets the canvas know whether translucency will be a factor. If the canvas knows there's no translucency, painting performance can be optimized. This is only supported by Mozilla-based browsers; use the standardized `canvas.getContext('2d', { alpha: false })` instead.
- `width`
  - : The width of the coordinate space in CSS pixels. Defaults to 300.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/canvas. Licence: CC BY-SA 2.5, code examples CC0.
