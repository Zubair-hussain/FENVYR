# CanvasRenderingContext2D: fillStyle property

The
**`CanvasRenderingContext2D.fillStyle`**
property of the [Canvas 2D API](https://developer.mozilla.org/en-US/docs/Web/API/Canvas_API) specifies the
color, gradient, or pattern to use inside shapes. The default style is `black`.

> [!NOTE]
> For more examples of fill and stroke styles, see [Applying styles and color](https://developer.mozilla.org/en-US/docs/Web/API/Canvas_API/Tutorial/Applying_styles_and_colors) in the [Canvas tutorial](https://developer.mozilla.org/en-US/docs/Web/API/Canvas_API/Tutorial).

## Value

One of the following:

- A string parsed as CSS `&lt;color&gt;` value.
- A `CanvasGradient` object (a linear or radial gradient).
- A `CanvasPattern` object (a repeating image).

## Examples

### Changing the fill color of a shape

This example applies a blue fill color to a rectangle.

#### HTML

```html
<canvas id="canvas"></canvas>
```

#### JavaScript

```js
const canvas = document.getElementById("canvas");
const ctx = canvas.getContext("2d");

ctx.fillStyle = "blue";
ctx.fillRect(10, 10, 100, 100);
```

#### Result

### Creating multiple fill colors using loops

In this example, we use two `for` loops to draw a grid of rectangles, each
having a different fill color. To achieve this, we use the two variables `i`
and `j` to generate a unique RGB color for each square, and only modify the
red and green values. (The blue channel has a fixed value.) By modifying the channels,
you can generate all kinds of palettes.

```html
<canvas id="my-canvas" width="150" height="150"></canvas>
```

```js
const canvas = document.getElementById("my-canvas");
const ctx = canvas.getContext("2d");

for (let i = 0; i < 6; i++) {
  for (let j = 0; j < 6; j++) {
    ctx.fillStyle = `rgb(
        ${Math.floor(255 - 42.5 * i)}
        ${Math.floor(255 - 42.5 * j)}
        0)`;
    ctx.fillRect(j * 25, i * 25, 25, 25);
  }
}
```

The result looks like this:

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/fillStyle. Licence: CC BY-SA 2.5, code examples CC0.
