# OffscreenCanvasRenderingContext2D

The **`OffscreenCanvasRenderingContext2D`** interface is a `CanvasRenderingContext2D` rendering context for drawing to the bitmap of an `OffscreenCanvas` object.
It is similar to the `CanvasRenderingContext2D` object, with the following differences:

- there is no support for user-interface features (`drawFocusIfNeeded`)
- its `canvas` attribute refers to an `OffscreenCanvas` object rather than a `<canvas>` element
- the bitmap for the placeholder `<canvas>` element belonging to the `OffscreenCanvas` object is updated during the rendering update of the `Window` or `Worker` that owns the `OffscreenCanvas`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/OffscreenCanvasRenderingContext2D. Licence: CC BY-SA 2.5, code examples CC0.
