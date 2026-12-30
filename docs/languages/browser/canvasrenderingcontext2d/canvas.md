# CanvasRenderingContext2D: canvas property

The **`CanvasRenderingContext2D.canvas`** property, part of the
[Canvas API](https://developer.mozilla.org/en-US/docs/Web/API/Canvas_API), is a read-only reference to the
`HTMLCanvasElement` object that is associated with a given context.

## Value

A `HTMLCanvasElement` object.

## Examples

Given this `<canvas>` element:

```html
<canvas id="canvas"></canvas>
```

… you can get a reference to the canvas element within the
`CanvasRenderingContext2D` by using the `canvas` property:

```js
const canvas = document.getElementById("canvas");
const ctx = canvas.getContext("2d");
ctx.canvas; // HTMLCanvasElement
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/canvas. Licence: CC BY-SA 2.5, code examples CC0.
