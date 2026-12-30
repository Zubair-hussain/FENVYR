# WebGLBuffer

The **WebGLBuffer** interface is part of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) and represents an opaque buffer object storing data such as vertices or colors.

## Description

The `WebGLBuffer` object does not define any methods or properties of its own and its content is not directly accessible. When working with `WebGLBuffer` objects, the following methods of the `WebGLRenderingContext` are useful:

- `WebGLRenderingContext.bindBuffer()`
- `WebGLRenderingContext.createBuffer()`
- `WebGLRenderingContext.deleteBuffer()`
- `WebGLRenderingContext.isBuffer()`

## Examples

### Creating a buffer

```js
const canvas = document.getElementById("canvas");
const gl = canvas.getContext("webgl");
const buffer = gl.createBuffer();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebGLBuffer. Licence: CC BY-SA 2.5, code examples CC0.
