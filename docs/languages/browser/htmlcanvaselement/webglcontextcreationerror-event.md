# HTMLCanvasElement: webglcontextcreationerror event

The **`webglcontextcreationerror`** event of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) is fired if the user agent is unable to create a `WebGLRenderingContext` context.

This event has a `WebGLContextEvent.statusMessage` property, which can contain a platform dependent string with more information about the failure.

This event does not bubble.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("webglcontextcreationerror", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onwebglcontextcreationerror = (event) => { }
```

## Event type

A `WebGLContextEvent`. Inherits from `Event`.

## Example

```js
const canvas = document.getElementById("canvas");

canvas.addEventListener("webglcontextcreationerror", (e) => {
  console.log(e.statusMessage || "Unknown error");
});

const gl = canvas.getContext("webgl");
// logs statusMessage or "Unknown error" if unable to create WebGL context
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLCanvasElement/webglcontextcreationerror_event. Licence: CC BY-SA 2.5, code examples CC0.
