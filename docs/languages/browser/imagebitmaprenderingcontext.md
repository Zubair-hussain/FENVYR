# ImageBitmapRenderingContext

The **`ImageBitmapRenderingContext`** interface is a canvas rendering context that provides the functionality to replace the canvas's contents with the given `ImageBitmap`. Its context id (the first argument to `HTMLCanvasElement.getContext()` or `OffscreenCanvas.getContext()`) is `"bitmaprenderer"`.

This interface is available in both the window and the [worker](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API) context.

## Instance properties

- `ImageBitmapRenderingContext.canvas` (read-only)
  - : A read-only reference to the `HTMLCanvasElement` or `OffscreenCanvas` object that is associated with the given context.

## Instance methods

- `ImageBitmapRenderingContext.transferFromImageBitmap()`
  - : Displays the given `ImageBitmap` in the canvas associated with this rendering context. Ownership of the `ImageBitmap` is transferred to the canvas. This was previously named `transferImageBitmap()`, but was renamed in a spec change. The old name is being kept as an alias to avoid code breakage.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ImageBitmapRenderingContext. Licence: CC BY-SA 2.5, code examples CC0.
