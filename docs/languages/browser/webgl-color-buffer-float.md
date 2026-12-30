# WEBGL_color_buffer_float extension

The **`WEBGL_color_buffer_float`** extension is part of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) and adds the ability to render to 32-bit floating-point color buffers.

WebGL extensions are available using the `WebGLRenderingContext.getExtension()` method.
For more information, see [Using WebGL extensions](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/Using_Extensions).

> [!NOTE]
> This extension is available to `WebGL 1` contexts only. For `WebGL 2`, use the `EXT_color_buffer_float` extension.
>
> The `OES_texture_float` extension implicitly enables this extension.

## Constants

- `ext.RGBA32F_EXT`
  - : RGBA 32-bit floating-point color-renderable format.
- `ext.RGB32F_EXT` ((deprecated))
  - : RGB 32-bit floating-point color-renderable format.
- `ext.FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE_EXT`
  - : ?
- `ext.UNSIGNED_NORMALIZED_EXT`
  - : ?

## Extended methods

This extension extends `WebGLRenderingContext.renderbufferStorage()`:

- The `internalformat` parameter now accepts `ext.RGBA32F_EXT` and `ext.RGB32F_EXT` ((deprecated)).

## Examples

```js
const ext = gl.getExtension("WEBGL_color_buffer_float");

gl.renderbufferStorage(gl.RENDERBUFFER, ext.RGBA32F_EXT, 256, 256);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WEBGL_color_buffer_float. Licence: CC BY-SA 2.5, code examples CC0.
