# WebGLFramebuffer

The **WebGLFramebuffer** interface is part of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) and represents a collection of buffers that serve as a rendering destination.

## Description

The `WebGLFramebuffer` object does not define any methods or properties of its own and its content is not directly accessible. When working with `WebGLFramebuffer` objects, the following methods of the `WebGLRenderingContext` are useful:

- `WebGLRenderingContext.bindFramebuffer()`
- `WebGLRenderingContext.createFramebuffer()`
- `WebGLRenderingContext.deleteFramebuffer()`
- `WebGLRenderingContext.isFramebuffer()`
- `WebGLRenderingContext.framebufferRenderbuffer()`
- `WebGLRenderingContext.framebufferTexture2D()`

## Examples

### Creating a frame buffer

```js
const canvas = document.getElementById("canvas");
const gl = canvas.getContext("webgl");
const buffer = gl.createFramebuffer();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebGLFramebuffer. Licence: CC BY-SA 2.5, code examples CC0.
