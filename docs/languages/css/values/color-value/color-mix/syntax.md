# `color-mix()` CSS function: Syntax

```css
/* Polar color space */
color-mix(in hsl, hsl(200 50 80), coral)
color-mix(in hsl, hsl(200 50 80) 20%, coral 80%)

/* Rectangular color space */
color-mix(in srgb, plum, #123456)
color-mix(in lab, plum 60%, #123456 50%)

/* With hue interpolation method */
color-mix(in lch increasing hue, hsl(200deg 50% 80%), coral)
color-mix(in lch longer hue, hsl(200deg 50% 80%) 44%, coral 16%)

/* With a color argument list */
color-mix(in oklab, teal)
color-mix(in oklab, teal 20%, olive 30%, blue 50%)
color-mix(in oklab, teal, olive, blue, purple)
```

### Parameters

The `color-mix( <color-interpolation-method>? , [ <color> && <percentage [0,100]>? ]#)` accepts the following parameters:

- `&lt;color-interpolation-method&gt;` (optional)
  - : Specifies what interpolation method should be used to mix the colors. It consists of the `in` keyword followed by a color space (one of the color spaces listed in the [formal syntax](#formal_syntax), defaulting to `oklab`), and, optionally, a `&lt;hue-interpolation-method&gt;`, which defaults to `shorter hue`.

- `&lt;color&gt;`
  - : A color to mix; can be any valid `<color>` value.

- `&lt;percentage&gt;` (optional)
  - : A percentage value specifying the amount of the corresponding color to mix; can be any `<percentage>` value between `0%` and `100%`, inclusive.

### Return value

A `<color>`; the result of mixing the colors, in the given `<color-space>`, in the specified amounts and hue direction.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/color_value/color-mix. Licence: CC BY-SA 2.5, code examples CC0.
