# Using CSS transforms: Examples

Here is an unaltered image of the MDN logo:

![MDN Logo](logo.png)

### Rotating

Here is the MDN logo rotated 90 degrees from its bottom-left corner.

```html
<img src="logo.png" alt="MDN Logo" />
```

```css
img {
  rotate: 90deg;
  transform-origin: bottom left;
}
```

### Skewing and translating

Here is the MDN logo, skewed by 10 degrees and translated by 150 pixels on the X-axis.

```html
<img src="logo.png" alt="MDN logo" />
```

```css
img {
  transform: skewX(10deg) translateX(150px);
  transform-origin: bottom left;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Transforms/Using. Licence: CC BY-SA 2.5, code examples CC0.
