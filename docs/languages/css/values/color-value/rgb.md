# `rgb()` CSS function

> [!NOTE]
> The `rgba()` functional notation is an alias for `rgb()`. They are exactly equivalent. It is recommended to use `rgb()`.

The **`rgb()`** functional notation expresses a color in the sRGB color space according to its red, green, and blue components. An optional alpha component represents the color's transparency.

```css
background: rgb(31 120 50);
```

```css
background: rgb(30% 20% 50%);
```

```css
background: rgb(255 122 127 / 80%);
```

```css
background: rgb(255 122 127 / 0.2);
```

```html
<section id="default-example">
  <div class="transition-all" id="example-element"></div>
</section>
```

```css
#example-element {
  min-width: 100%;
  min-height: 100%;
  padding: 10%;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/color_value/rgb. Licence: CC BY-SA 2.5, code examples CC0.
