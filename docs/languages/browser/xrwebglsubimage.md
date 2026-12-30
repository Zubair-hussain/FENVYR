# XRWebGLSubImage

> This is experimental.

The **`XRWebGLSubImage`** interface is used during rendering of WebGL layers.

## Instance properties

_Inherits properties from its parent, `XRSubImage`._

- `XRWebGLSubImage.colorTexture` (read-only) (experimental)
  - : A color `WebGLTexture` object for the `XRCompositionLayer` to render.
- `XRWebGLSubImage.depthStencilTexture` (read-only) (experimental)
  - : A depth/stencil `WebGLTexture` object for the `XRCompositionLayer` to render.
- `XRWebGLSubImage.imageIndex` (read-only) (experimental)
  - : A number representing the offset into the texture array if the layer was requested with `texture-array`; [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null) otherwise.
- `XRWebGLSubImage.colorTextureWidth` (read-only) (experimental)
  - : A number representing the width in pixels of the GL attachment.
- `XRWebGLSubImage.colorTextureHeight` (read-only) (experimental)
  - : A number representing the height in pixels of the GL attachment.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XRWebGLSubImage. Licence: CC BY-SA 2.5, code examples CC0.
