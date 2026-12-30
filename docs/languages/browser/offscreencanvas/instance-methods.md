# OffscreenCanvas: Instance methods

- `OffscreenCanvas.getContext()`
  - : Returns a drawing context for the offscreen canvas, or [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null) if the context identifier is not supported, or the offscreen canvas has already been set to a different context mode.
- `OffscreenCanvas.convertToBlob()`
  - : Creates a `Blob` object representing the image contained in the canvas.
- `OffscreenCanvas.transferToImageBitmap()`
  - : Creates an `ImageBitmap` object from the most recently rendered image of the `OffscreenCanvas`. See its reference for important notes on managing this `ImageBitmap`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/OffscreenCanvas. Licence: CC BY-SA 2.5, code examples CC0.
