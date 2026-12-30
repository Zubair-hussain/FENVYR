# WebGLRenderbuffer

The **WebGLRenderbuffer** interface is part of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) and represents a buffer that can contain an image, or that can be a source or target of a rendering operation.

## Description

The `WebGLRenderbuffer` object does not define any methods or properties of its own and its content is not directly accessible. When working with `WebGLRenderbuffer` objects, the following methods are useful:

- `WebGLRenderingContext.bindRenderbuffer()`
- `WebGLRenderingContext.createRenderbuffer()`
- `WebGLRenderingContext.deleteRenderbuffer()`
- `WebGLRenderingContext.framebufferRenderbuffer()`
- `WebGLRenderingContext.getRenderbufferParameter()`
- `WebGLRenderingContext.isRenderbuffer()`
- `WebGLRenderingContext.renderbufferStorage()`
- `WebGL2RenderingContext.renderbufferStorageMultisample()`

## Examples

### Creating a render buffer

```js
const canvas = document.getElementById("canvas");
const gl = canvas.getContext("webgl");
const buffer = gl.createRenderbuffer();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebGLRenderbuffer. Licence: CC BY-SA 2.5, code examples CC0.
