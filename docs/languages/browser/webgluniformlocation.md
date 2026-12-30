# WebGLUniformLocation

The **WebGLUniformLocation** interface is part of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) and represents the location of a uniform variable in a shader program.

## Description

The `WebGLUniformLocation` object does not define any methods or properties of its own and its content is not directly accessible. When working with `WebGLUniformLocation` objects, the following methods of the `WebGLRenderingContext` are useful:

- `WebGLRenderingContext.getUniformLocation()`
- `WebGLRenderingContext.uniform()`

## Examples

### Getting a uniform location

```js
const canvas = document.getElementById("canvas");
const gl = canvas.getContext("webgl");

const location = gl.getUniformLocation(WebGLProgram, "uniformName");
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebGLUniformLocation. Licence: CC BY-SA 2.5, code examples CC0.
