# `light-dark()` CSS function: Syntax

```css
/* Named color values */
light-dark(
  black,
  white
);

/* RGB color values */
light-dark(
  rgb(0 0 0),
  rgb(255 255 255)
);

/* image url values */
light-dark(
  url("light-icon.png"),
  url("dark-icon.png")
);

/* linear-gradient values */
light-dark(
  linear-gradient(135deg, ghostwhite 20%, tomato),
  linear-gradient(45deg, darkslategray 20%, gold)
);

/* Custom properties */
light-dark(
  var(--light),
  var(--dark)
);
```

### Values

The light-dark() function has two forms:

- Accepts two `<color>` values:
  - `<color>` (light)
    - : The `&lt;color&gt;` value used when the `color-scheme` is `light` or no preference is set.
  - `<color>` (dark)
    - : The `&lt;color&gt;` value used when the `color-scheme` is `dark`.
- Accepts two `<image>` values:
  - `<image>` (light)
    - : The `&lt;image&gt;` value used when the `color-scheme` is `light` or no preference is set.
  - `<image>` (dark)
    - : The `&lt;image&gt;` value used when the `color-scheme` is `dark`.
  - `none`
    - : The `none` keyword produces a fully transparent image with no natural size.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/color_value/light-dark. Licence: CC BY-SA 2.5, code examples CC0.
