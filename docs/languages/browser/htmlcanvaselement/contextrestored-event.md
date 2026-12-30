# HTMLCanvasElement: contextrestored event

The **`contextrestored`** event of the [Canvas API](https://developer.mozilla.org/en-US/docs/Web/API/Canvas_API) is fired if the user agent restores the backing storage for a [`CanvasRenderingContext2D`](https://developer.mozilla.org/en-US/docs/Web/API/CanvasRenderingContext2D).

You can redraw, re-retrieve resources, and reinitialize the state of your context after receiving this event.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("contextrestored", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
oncontextrestored = (event) => { }
```

## Event type

A generic `Event`.

## Example

The code fragment below detects the context restored event.

```js
const canvas = document.getElementById("canvas");

canvas.addEventListener("contextrestored", (e) => {
  console.log(e);
  // call to redrawCanvas() or similar
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLCanvasElement/contextrestored_event. Licence: CC BY-SA 2.5, code examples CC0.
