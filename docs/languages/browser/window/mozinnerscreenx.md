# Window: mozInnerScreenX property

> This is not standard.

Gets the X coordinate of the top-left corner of the window's viewport, in screen
coordinates.

> [!NOTE]
> This coordinate is reported in CSS pixels, not in hardware pixels. That means it can be affected by the zoom level; to compute the actual number of physical screen pixels, you should use the `nsIDOMWindowUtils.screenPixelsPerCSSPixel` property.

## Value

The `window.mozInnerScreenX` property is a floating point, read-only value; it has no default value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/mozInnerScreenX. Licence: CC BY-SA 2.5, code examples CC0.
