# `conic-gradient()` CSS function

The **`conic-gradient()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions) creates an image consisting of a gradient with color transitions rotated around a center point (rather than radiating from the center). Example conic gradients include pie charts and color wheels. The result of the `conic-gradient()` function is an object of the `gradient` data type, which is a special kind of `image`.

```css
background: conic-gradient(red, orange, yellow, green, blue);
```

```css
background: conic-gradient(
  from 0.25turn at 50% 30%,
  #f69d3c,
  10deg,
  #3f87a6,
  350deg,
  #ebf8e1
);
```

```css
background: conic-gradient(from 3.1416rad at 10% 50%, #e66465, #9198e5);
```

```css
background: conic-gradient(
  red 6deg,
  orange 6deg 18deg,
  yellow 18deg 45deg,
  green 45deg 110deg,
  blue 110deg 200deg,
  purple 200deg
);
```

```html
<section class="display-block" id="default-example">
  <div id="example-element"></div>
</section>
```

```css
#example-element {
  min-height: 100%;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/gradient/conic-gradient. Licence: CC BY-SA 2.5, code examples CC0.
