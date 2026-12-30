# `ellipse()` CSS function

The **`ellipse()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) function is one of the `basic-shape` [data types](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Data_types).

```css
clip-path: ellipse(20px 50px);
```

```css
clip-path: ellipse(4rem 50% at right center);
```

```css
clip-path: ellipse(closest-side closest-side at 5rem 6rem);
```

```css
clip-path: ellipse(closest-side farthest-side);
```

```css
clip-path: ellipse(closest-corner closest-corner at 25% 25%);
```

```css
clip-path: ellipse(closest-side closest-corner at 25% 25%);
```

```css
clip-path: ellipse(closest-side farthest-corner at 25% 25%);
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
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/basic-shape/ellipse. Licence: CC BY-SA 2.5, code examples CC0.
