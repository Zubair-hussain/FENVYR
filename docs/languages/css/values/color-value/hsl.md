# `hsl()` CSS function

> [!NOTE]
> The `hsla()` functional notation is an alias for `hsl()`. They are exactly equivalent. It is recommended to use `hsl()`.

The **`hsl()`** functional notation expresses a color in the sRGB color space according to its _hue_, _saturation_, and _lightness_ components. An optional _alpha_ component represents the color's transparency.

Defining _complementary colors_ with `hsl()` can be done by adding or subtracting 180 degrees from the hue value, as they are positioned on the same diameter of the color wheel. For example, if the hue angle of a color is `10deg`, its complementary has `190deg` as its hue angle.

```css
background: hsl(50 80% 40%);
```

```css
background: hsl(150deg 30% 60%);
```

```css
background: hsl(0.3turn 60% 45% / 0.7);
```

```css
background: hsl(0 80% 50% / 25%);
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
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/color_value/hsl. Licence: CC BY-SA 2.5, code examples CC0.
