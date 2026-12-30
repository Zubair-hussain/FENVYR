# `circle()` CSS function

The **`circle()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions) defines a circle using a radius and a position. It is one of the `basic-shape` data types.

```css
clip-path: circle(50px);
```

```css
clip-path: circle(6rem at right center);
```

```css
clip-path: circle(10% at 2rem 90%);
```

```css
clip-path: circle(closest-side at 5rem 6rem);
```

```css
clip-path: circle(farthest-side);
```

```css
clip-path: circle(closest-corner at 70% 70%);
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
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/basic-shape/circle. Licence: CC BY-SA 2.5, code examples CC0.
