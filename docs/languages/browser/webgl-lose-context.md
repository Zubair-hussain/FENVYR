# WEBGL_lose_context extension

The **WEBGL_lose_context** extension is part of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) and exposes functions to simulate losing and restoring a `WebGLRenderingContext`.

WebGL extensions are available using the `WebGLRenderingContext.getExtension()` method.
For more information, see [Using WebGL extensions](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/Using_Extensions).

> [!NOTE]
> This extension is available to both, `WebGL1` and `WebGL2` contexts.

## Instance methods

- `WEBGL_lose_context.loseContext()`
  - : Simulates losing the context.
- `WEBGL_lose_context.restoreContext()`
  - : Simulates restoring the context.

## Examples

With this extension, you can simulate the [`webglcontextlost`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLCanvasElement/webglcontextlost_event) and [`webglcontextrestored`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLCanvasElement/webglcontextrestored_event) events:

```js
const canvas = document.getElementById("canvas");
const gl = canvas.getContext("webgl");

canvas.addEventListener("webglcontextlost", (event) => {
  console.log(event);
});

gl.getExtension("WEBGL_lose_context").loseContext();

// WebGLContextEvent event with type "webglcontextlost" is logged.
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WEBGL_lose_context. Licence: CC BY-SA 2.5, code examples CC0.
