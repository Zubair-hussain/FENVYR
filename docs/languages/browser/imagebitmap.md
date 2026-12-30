# ImageBitmap

The **`ImageBitmap`** interface represents a bitmap image which can be drawn to a `<canvas>` without undue latency. It can be created from a variety of source objects using the `Window.createImageBitmap()` or `WorkerGlobalScope.createImageBitmap()` factory method. `ImageBitmap` provides an asynchronous and resource efficient pathway to prepare textures for rendering in WebGL.

`ImageBitmap` is a [transferable object](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Transferable_objects).

## Instance properties

- `ImageBitmap.height` (read-only)
  - : An `unsigned long` representing the height, in CSS pixels, of the `ImageBitmap`.
- `ImageBitmap.width` (read-only)
  - : An `unsigned long` representing the width, in CSS pixels, of the `ImageBitmap`.

## Instance methods

- `ImageBitmap.close()`
  - : Disposes of all graphical resources associated with an `ImageBitmap`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ImageBitmap. Licence: CC BY-SA 2.5, code examples CC0.
