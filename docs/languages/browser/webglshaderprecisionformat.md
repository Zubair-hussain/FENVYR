# WebGLShaderPrecisionFormat

The **WebGLShaderPrecisionFormat** interface is part of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) and represents the information returned by calling the `WebGLRenderingContext.getShaderPrecisionFormat()` method.

## Instance properties

- `WebGLShaderPrecisionFormat.rangeMin` (read-only)
  - : The base 2 log of the absolute value of the minimum value that can be represented.
- `WebGLShaderPrecisionFormat.rangeMax` (read-only)
  - : The base 2 log of the absolute value of the maximum value that can be represented.
- `WebGLShaderPrecisionFormat.precision` (read-only)
  - : The number of bits of precision that can be represented. For integer formats this value is always 0.

## Examples

A `WebGLShaderPrecisionFormat` object is returned by the `WebGLRenderingContext.getShaderPrecisionFormat()` method.

```js
const canvas = document.getElementById("canvas");
const gl = canvas.getContext("webgl");
gl.getShaderPrecisionFormat(gl.VERTEX_SHADER, gl.MEDIUM_FLOAT);
// WebGLShaderPrecisionFormat { rangeMin: 127, rangeMax: 127, precision: 23 }
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebGLShaderPrecisionFormat. Licence: CC BY-SA 2.5, code examples CC0.
