# WebGLRenderingContext: The WebGL context

The following properties and methods provide general information and functionality to deal with the WebGL context:

- `WebGLRenderingContext.canvas` (read-only)
  - : A back-reference to the `HTMLCanvasElement`. Might be [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null) if it is not associated with a `<canvas>` element.
- `WebGLRenderingContext.drawingBufferWidth` (read-only)
  - : The width of the current drawing buffer. Should match the width of the canvas element associated with this context.
- `WebGLRenderingContext.drawingBufferHeight` (read-only)
  - : The height of the current drawing buffer. Should match the height of the canvas element associated with this context.
- `WebGLRenderingContext.getContextAttributes()`
  - : Returns a `WebGLContextAttributes` object that contains the actual context parameters. Might return [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null), if the context is lost.
- `WebGLRenderingContext.isContextLost()`
  - : Returns `true` if the context is lost, otherwise returns `false`.
- `WebGLRenderingContext.makeXRCompatible()`
  - : Ensures the context is compatible with the user's XR hardware, re-creating the context if necessary with a new configuration to do so. This can be used to start an application using standard 2D presentation, then transition to using a VR or AR mode later.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebGLRenderingContext. Licence: CC BY-SA 2.5, code examples CC0.
