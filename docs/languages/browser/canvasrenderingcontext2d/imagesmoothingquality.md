# CanvasRenderingContext2D: imageSmoothingQuality property

The **`imageSmoothingQuality`** property of the
`CanvasRenderingContext2D` interface, part of the [Canvas API](https://developer.mozilla.org/en-US/docs/Web/API/Canvas_API), lets you set the quality of
image smoothing.

> [!NOTE]
> For this property to have an effect,
> `imageSmoothingEnabled`
> must be `true`.

## Value

One of the following:

- `"low"`
  - : Low quality.
- `"medium"`
  - : Medium quality.
- `"high"`
  - : High quality.

The default value is `"low"`.

## Examples

### Setting image smoothing quality

This example uses the `imageSmoothingQuality` property with a scaled image.

#### HTML

```html
<canvas id="canvas"></canvas>
```

#### JavaScript

```js
const canvas = document.getElementById("canvas");
const ctx = canvas.getContext("2d");

let img = new Image();
img.src = "canvas_create_pattern.png";
img.onload = () => {
  ctx.imageSmoothingQuality = "low";
  ctx.drawImage(img, 0, 0, 300, 150);
};
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/imageSmoothingQuality. Licence: CC BY-SA 2.5, code examples CC0.
