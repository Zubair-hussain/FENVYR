# `clip-path` CSS property: Examples

### Shapes and geometry boxes

In this example, two triangles are created by defining a `polygon()` as the clip path on `<div>` elements. Each one has a solid colored background and a thick `border`. The second `<div>` element has its reference box set to `content-box`:

#### HTML

```html
<div></div>
<div></div>
```

#### CSS

```css
body {
  display: flex;
  gap: 20px;
  flex-flow: row wrap;
}
```

```css
div {
  height: 200px;
  width: 200px;
  box-sizing: border-box;
  background-color: rebeccapurple;
  border: 20px solid magenta;

  clip-path: polygon(50% 0, 100% 100%, 0 100%);
}

div:last-of-type {
  clip-path: content-box polygon(50% 0, 100% 100%, 0 100%);
}
```

#### Results

For the first triangle, we didn't specify a reference box; it therefore defaults to `border-box`, with the 0% and 100% positions located on the outside edge of the border. In the second example, we set the `<geometry-box>` to `content-box`, meaning the reference box for the basic shape is the outer edge of the content area, which is inside the padding box. Because our example has no `padding`, this is the inner edge of the border.

### `shape()` versus `path()` functions

Expanding on the previous example, we create the same triangle with different `<basic-shape>` values, demonstrating how the `shape()` and `path()` functions can also be used to create clipping paths, with `shape()` being a more flexible solution.

We use `path()` to define the first element's clipping path, and `shape()` for the second, both using the default `border-box` as their reference box:

```css
div {
  clip-path: path("M100 0 L200 200 L0 200 Z");
}

div:last-of-type {
  clip-path: shape(from 50% 0, line to 100% 100%, line to 0 100%, close);
}
```

As a result, the path defined with the shape() function grows with the element, whereas the path() version does not:

Because the `shape()` function allows using `percentage` values (and [custom properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*) too), it is more robust.

We'll demonstrate this by increasing the size of the underlying element:

```css
div {
  width: 250px;
  height: 250px;
}
```

The visibility, or at least partial visibility, of the four border sides in the clip path example defined by the `shape()` function is due to the percentage values allowing the path to grow with the element. In the `path()` version, the element grew, but not the shape. As a result, the top and left borders are partially visible while the right and bottom borders are clipped out.

### SVG as clip source

In this example, we define SVG `<clipPath>` elements to use as a `clip-path` source.

#### HTML

We include two `<div>` elements and an `<svg>` element containing two `<clipPath>` elements. One `<clipPath>` contains four `<rect>` elements that together define window panes, leaving a cross of blank space in the middle, and the other contains two crossing `<rect>` elements.

```html
<svg height="0" width="0">
  <defs>
    <clipPath id="window">
      <rect y="0" x="0" width="80" height="80" />
      <rect y="0" x="120" width="80" height="80" />
      <rect y="120" x="0" width="80" height="80" />
      <rect y="120" x="120" width="80" height="80" />
    </clipPath>
    <clipPath id="cross">
      <rect y="0" x="80" width="40" height="200" />
      <rect y="80" x="0" width="200" height="40" />
    </clipPath>
  </defs>
</svg>

<div class="window">Window</div>
<div class="cross">Cross</div>
```

#### CSS

We use [flexbox](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Flexible_box_layout) to allow our elements to sit side-by-side with a gap between them, if there is space available. We define a `conic-gradient()` background image on both `<div>` elements, providing an interesting visual to clip, along with a `border`.

```css
body {
  display: flex;
  gap: 20px;
  flex-flow: row wrap;
  font: 2em sans-serif;
}

div {
  width: 200px;
  height: 200px;
  background-image: conic-gradient(
    at center,
    rebeccapurple,
    green,
    lightblue,
    rebeccapurple
  );

  border: 5px solid;
  box-sizing: border-box;
}
```

We then set the `id` of the `<clipPath>` as the `<clip-source>`. We center the text in the `cross` example vertically using `align-content`, as otherwise the text would be clipped, as is happening in the `window` example.

```css
.window {
  clip-path: url("#window");
}

.cross {
  clip-path: url("#cross");
  align-content: center;
}
```

#### Results

The elements, including their border and text, are clipped, with only the parts overlapping the `<clipPath>` elements being drawn to the page.

### The various value types

This example demonstrates the various values of the `clip-path` property clipping an HTML `<img>`.

#### HTML

The HTML includes an `<img>` that will be clipped, a star-shaped `<clipPath>`, and a `<select>` element to choose a `clip-path` property value from.

```html
<img
  id="clipped"
  src="https://mdn.github.io/shared-assets/images/examples/progress-pride-flag.jpg"
  alt="Pride flag" />
<svg height="0" width="0">
  <defs>
    <clipPath id="star">
      <path d="M100,0 42,180 196,70 4,70 158,180z" />
    </clipPath>
  </defs>
</svg>

<select id="clipPath">
  <option value="none">none</option>
  <option value="circle(100px at 110px 100px)">circle</option>
  <option value="url(#star)" selected>star</option>
  <option value="inset(20px round 20px)">inset</option>
  <option value="rect(20px 150px 200px 20px round 10%)">rect</option>
  <option value="xywh(0 20% 90% 67% round 0 0 5% 5px)">xywh</option>
  <option value="path('M 0 200 L 0,110 A 110,90 0,0,1 240,100 L 200 340 z')">
    path
  </option>
</select>
```

```html
<pre id="log"></pre>
```

#### CSS

The initial rendering includes the star as the `clip-path` source.

```css
#clipped {
  margin-bottom: 20px;
  clip-path: url("#star");
}
```

#### JavaScript

When you select a new option from the `<select>` menu, an event handler updates the value of the `clip-path` set on the `<img>`.

```js
const clipPathSelect = document.getElementById("clipPath");
clipPathSelect.addEventListener("change", (evt) => {
  const path = evt.target.value;
  document.getElementById("clipped").style.clipPath = path;
  log(`clip-path: ${path};`);
});
```

```js
function log(text) {
  const logElement = document.querySelector("#log");
  logElement.innerText = `${text}`;
  logElement.scrollTop = logElement.scrollHeight;
}
```

#### Result

Select different options to change the `clip-path` value.

> [!NOTE]
> While it is possible to define a path of text, if you want to clip a background image to text rather than a shape, see the `background-clip` property.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/clip-path. Licence: CC BY-SA 2.5, code examples CC0.
