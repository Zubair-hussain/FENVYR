# `filter` CSS property

The **`filter`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property applies graphical effects like blur or color shift to an element. Filters are commonly used to adjust the rendering of images, backgrounds, and borders.

Several [functions](#functions), such as `blur()` and `contrast()`, are available to help you achieve predefined effects.

```css
filter: url("/shared-assets/images/examples/shadow.svg#element-id");
```

```css
filter: blur(5px);
```

```css
filter: contrast(200%);
```

```css
filter: grayscale(80%);
```

```css
filter: hue-rotate(90deg);
```

```css
filter: drop-shadow(16px 16px 20px red) invert(75%);
```

```html
<section id="default-example">
  <div class="example-container">
    <img
      id="example-element"
      src="/shared-assets/images/examples/firefox-logo.svg"
      width="200" />
  </div>
</section>
```

```css
.example-container {
  background-color: white;
  width: 260px;
  height: 260px;
  display: flex;
  align-items: center;
  justify-content: center;
}

#example-element {
  flex: 1;
  padding: 30px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/filter. Licence: CC BY-SA 2.5, code examples CC0.
