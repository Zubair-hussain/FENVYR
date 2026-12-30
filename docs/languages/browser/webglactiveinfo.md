# WebGLActiveInfo

The **`WebGLActiveInfo`** interface is part of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) and represents the information returned by calling the `WebGLRenderingContext.getActiveAttrib()` and `WebGLRenderingContext.getActiveUniform()` methods.

## Instance properties

- `WebGLActiveInfo.name` (read-only)
  - : The name of the requested variable.
- `WebGLActiveInfo.size` (read-only)
  - : The size of the requested variable.
- `WebGLActiveInfo.type` (read-only)
  - : The type of the requested variable.

## Examples

A `WebGLActiveInfo` object is returned by:

- `WebGLRenderingContext.getActiveAttrib()`
- `WebGLRenderingContext.getActiveUniform()` or
- `WebGL2RenderingContext.getTransformFeedbackVarying()`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebGLActiveInfo. Licence: CC BY-SA 2.5, code examples CC0.
