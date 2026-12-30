# Applying styles and colors: Patterns

In one of the examples on the previous page, we used a series of loops to create a pattern of images. There is, however, a much simpler method: the `createPattern()` method.

- `createPattern(image, type)`
  - : Creates and returns a new canvas pattern object. `image` is the source of the image (that is, an `HTMLImageElement`, a `SVGImageElement`, another `HTMLCanvasElement` or an `OffscreenCanvas`, an `HTMLVideoElement` or a `VideoFrame`, or an `ImageBitmap`). `type` is a string indicating how to use the image.

The type specifies how to use the image in order to create the pattern, and must be one of the following string values:

- `repeat`
  - : Tiles the image in both vertical and horizontal directions.
- `repeat-x`
  - : Tiles the image horizontally but not vertically.
- `repeat-y`
  - : Tiles the image vertically but not horizontally.
- `no-repeat`
  - : Doesn't tile the image. It's used only once.

We use this method to create a `CanvasPattern` object which is very similar to the gradient methods we've seen above. Once we've created a pattern, we can assign it to the `fillStyle` or `strokeStyle` properties. For example:

```js
const img = new Image();
img.src = "some-image.png";
const pattern = ctx.createPattern(img, "repeat");
```

> [!NOTE]
> Like with the `drawImage()` method, you must make sure the image you use is loaded before calling this method or the pattern may be drawn incorrectly.

### A `createPattern` example

In this last example, we'll create a pattern to assign to the `fillStyle` property. The only thing worth noting is the use of the image's `onload` handler. This is to make sure the image is loaded before it is assigned to the pattern.

```js
function draw() {
  const ctx = document.getElementById("my-canvas").getContext("2d");

  // create new image object to use as pattern
  const img = new Image();
  img.src = "canvas_create_pattern.png";
  img.onload = () => {
    // create pattern
    const pattern = ctx.createPattern(img, "repeat");
    ctx.fillStyle = pattern;
    ctx.fillRect(0, 0, 150, 150);
  };
}
```

```html
<canvas id="my-canvas" width="150" height="150" role="presentation"></canvas>
```

```js
draw();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Canvas_API/Tutorial/Applying_styles_and_colors. Licence: CC BY-SA 2.5, code examples CC0.
