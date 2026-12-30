# `hwb()` CSS function

The **`hwb()`** functional notation expresses a color in the sRGB color space according to its hue, whiteness, and blackness. An optional alpha component represents the color's transparency.

```css
background: hwb(12 50% 0%);
```

```css
background: hwb(50deg 30% 40%);
```

```css
background: hwb(0.5turn 10% 0% / 0.5);
```

```css
background: hwb(0 100% 0% / 50%);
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
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/color_value/hwb. Licence: CC BY-SA 2.5, code examples CC0.
