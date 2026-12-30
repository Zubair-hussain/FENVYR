# `linear-gradient()` CSS function: Examples

### Gradient at a 45-degree angle

```css
body {
  width: 100vw;
  height: 100vh;
}
```

```css
body {
  background: linear-gradient(45deg, red, blue);
}
```

### Gradient that starts at 60% of the gradient line

```css
body {
  width: 100vw;
  height: 100vh;
}
```

```css
body {
  background: linear-gradient(135deg, orange 60%, cyan);
}
```

### Interpolation in rectangular color space

```css
body {
  width: 100vw;
  height: 100vh;
}
```

```css
body {
  background: linear-gradient(90deg in oklab, blue, red);
}
```

### Interpolating with hue

```html
<div class="shorter">shorter hue</div>
<div class="longer">longer hue</div>
```

```css
div {
  height: 50vh;
  color: white;
  font-weight: bolder;
}
```

In this example for interpolation, [hsl](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/hsl) color system is being used and [hue](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/hue) is being interpolated.

```css
.shorter {
  background: linear-gradient(90deg in hsl shorter hue, red, blue);
}

.longer {
  background: linear-gradient(90deg in hsl longer hue, red, blue);
}
```

The box on the top uses [shorter interpolation](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/hue-interpolation-method#shorter), meaning color goes straight from red to blue using the shorter arc on [color wheel](https://developer.mozilla.org/en-US/docs/Glossary/Color_wheel). The box on the bottom uses [longer interpolation](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/hue-interpolation-method#longer), meaning the color goes from red to blue using the longer arc, traversing through greens, yellows, and oranges.

### Gradient with multi-position color-stops

This example uses multi-position color-stops, with adjacent colors having the same color-stop value, creating a striped effect.

```css
body {
  width: 100vw;
  height: 100vh;
}
```

```css
body {
  background: linear-gradient(
    to right,
    red 20%,
    orange 20% 40%,
    yellow 40% 60%,
    green 60% 80%,
    blue 80%
  );
}
```

### More linear-gradient examples

Please see [using CSS gradients](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Images/Using_gradients) for more examples.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/gradient/linear-gradient. Licence: CC BY-SA 2.5, code examples CC0.
