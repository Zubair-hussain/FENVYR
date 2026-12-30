# WebGLObject

> This is experimental.

The **`WebGLObject`** is part of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) and is the parent interface for all WebGL objects.

This object has no public properties or methods on its own.

If the WebGL context is lost, the internal _invalidated_ flag of all `WebGLObject` instances is set to `true`.

## Objects inheriting from `WebGLObject`

WebGL 1:

- `WebGLBuffer`
- `WebGLFramebuffer`
- `WebGLProgram`
- `WebGLRenderbuffer`
- `WebGLShader`
- `WebGLTexture`

WebGL 2:

- `WebGLQuery` (and `WebGLTimerQueryEXT`)
- `WebGLSampler`
- `WebGLSync`
- `WebGLTransformFeedback`
- `WebGLVertexArrayObject` (and `WebGLVertexArrayObjectOES`)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebGLObject. Licence: CC BY-SA 2.5, code examples CC0.
