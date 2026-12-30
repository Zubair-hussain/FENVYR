# `polygon()` CSS function

The **`polygon()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) function is one of the `basic-shape` [data types](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Data_types). It's used to draw a [polygon](https://en.wikipedia.org/wiki/Polygon) by providing one or more pairs of coordinates, each of which represents a vertex of the shape.

```css
clip-path: polygon(
  0% 20%,
  60% 20%,
  60% 0%,
  100% 50%,
  60% 100%,
  60% 80%,
  0% 80%
);
```

```css
clip-path: polygon(50% 0%, 100% 50%, 50% 100%, 0% 50%);
```

```html
<section class="default-example" id="default-example">
  <div class="transition-all" id="example-element"></div>
</section>
```

```css
#default-example {
  background: #ffee99;
}

#example-element {
  background: linear-gradient(to bottom right, #ff5522, #0055ff);
  width: 100%;
  height: 100%;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/basic-shape/polygon. Licence: CC BY-SA 2.5, code examples CC0.
