# `<basic-shape>` CSS type

The **`<basic-shape>`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [data type](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Data_types) represents a shape.

```css
clip-path: inset(22% 12% 15px 35px);
```

```css
clip-path: circle(6rem at 12rem 8rem);
```

```css
clip-path: ellipse(115px 55px at 50% 40%);
```

```css
clip-path: polygon(
  50% 2.4%,
  34.5% 33.8%,
  0% 38.8%,
  25% 63.1%,
  19.1% 97.6%,
  50% 81.3%,
  80.9% 97.6%,
  75% 63.1%,
  100% 38.8%,
  65.5% 33.8%
);
```

```css
clip-path: path("M 50,245 A 160,160 0,0,1 360,120 z");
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
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/basic-shape. Licence: CC BY-SA 2.5, code examples CC0.
