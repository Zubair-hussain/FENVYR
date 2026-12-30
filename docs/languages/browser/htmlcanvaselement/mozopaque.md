# HTMLCanvasElement: mozOpaque property

> This is not standard.

The non-standard **`HTMLCanvasElement.mozOpaque`** property is
a boolean value reflecting the [`moz-opaque`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/canvas#moz-opaque) HTML
attribute of the `<canvas>` element. It lets the canvas know whether or
not translucency will be a factor. If the canvas knows there's no translucency, painting
performance can be optimized.

> [!NOTE]
> This has been standardized as setting the `alpha` option to
> `false` when creating a drawing context with
> `HTMLCanvasElement.getContext()`. Use of `mozOpaque` should be
> avoided. Firefox will stop supporting it in the future.

## Value

A boolean value.

## Examples

Given this `<canvas>` element:

```html
<canvas id="canvas" width="300" height="300" moz-opaque></canvas>
```

You can get or set the `mozOpaque` property. For example, you could
conditionally set it to `true` if `mimeType === 'image/jpeg'`, or
similar, to gain performance in your application when translucency is not needed.

```js
const canvas = document.getElementById("canvas");
console.log(canvas.mozOpaque); // true
// deactivate it
canvas.mozOpaque = false;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLCanvasElement/mozOpaque. Licence: CC BY-SA 2.5, code examples CC0.
