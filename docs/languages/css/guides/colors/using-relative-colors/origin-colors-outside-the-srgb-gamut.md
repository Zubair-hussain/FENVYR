# Using relative colors: Origin colors outside the sRGB gamut

Converting an origin color to the output color space does not clamp its channels to that space's usual range. In the following example, `color(display-p3 1 0.5 0.5)` is inside the Display P3 gamut but outside sRGB—its red channel, expressed on the `rgb()` scale, is approximately `273.88`, which is greater than `255`. The `background-color` calculation uses that out-of-range value, so the red value ends up as `272.88`. No clamping ever happens in this calculation. Whether the final background color can be rendered accurately depends on the display's capability.

```css
.very-red {
  --origin: color(display-p3 1 0.5 0.5);
  background-color: rgb(from var(--origin) calc(r - 1) g b);
}
```

The absolute `rgb()` notation does clamp its arguments, so if you write `--origin: rgb(273.88 117.95 123.15)`, then the red channel would start at `255` and the background color's red channel would be `254`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Colors/Using_relative_colors. Licence: CC BY-SA 2.5, code examples CC0.
