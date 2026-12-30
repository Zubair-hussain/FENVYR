# OES_element_index_uint extension

The **`OES_element_index_uint`** extension is part of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) and adds support for `gl.UNSIGNED_INT` types to `WebGLRenderingContext.drawElements()`.

WebGL extensions are available using the `WebGLRenderingContext.getExtension()` method.
For more information, see [Using WebGL extensions](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/Using_Extensions).

> [!NOTE]
> This extension is only available to `WebGL1` contexts. In `WebGL2`, the functionality of this extension is available on the WebGL2 context by default.

## Extended methods

This extension extends `WebGLRenderingContext.drawElements()`:

- The `type` parameter now accepts `gl.UNSIGNED_INT`.

## Examples

```js
const ext = gl.getExtension("OES_element_index_uint");

gl.drawElements(gl.POINTS, 8, gl.UNSIGNED_INT, 0);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/OES_element_index_uint. Licence: CC BY-SA 2.5, code examples CC0.
