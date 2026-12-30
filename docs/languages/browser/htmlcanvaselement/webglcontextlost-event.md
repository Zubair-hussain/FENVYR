# HTMLCanvasElement: webglcontextlost event

The **`webglcontextlost`** event of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) is fired if the user agent detects that the drawing buffer associated with a `WebGLRenderingContext` object has been lost.

This event does not bubble.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("webglcontextlost", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onwebglcontextlost = (event) => { }
```

## Event type

A `WebGLContextEvent`. Inherits from `Event`.

## Example

With the help of the `WEBGL_lose_context` extension, you can simulate the `webglcontextlost` event:

```js
const canvas = document.getElementById("canvas");
const gl = canvas.getContext("webgl");

canvas.addEventListener("webglcontextlost", (event) => {
  console.log(event);
});

gl.getExtension("WEBGL_lose_context").loseContext();

// "webglcontextlost" event is logged.
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLCanvasElement/webglcontextlost_event. Licence: CC BY-SA 2.5, code examples CC0.
