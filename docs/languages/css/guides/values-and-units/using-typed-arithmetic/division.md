# Using CSS typed arithmetic: Division

When dividing values in CSS, you can divide a value with a unit by a unitless value:

```css
calc(1000px / 2) /* 500px */
calc(360deg / 4) /* 90deg */
```

However, you can't divide a unitless value by a value with a unit as that doesn't make sense:

```css
calc(1000 / 2px) /* ?!? */
```

When a value of any numeric data type is divided by a value of the same type, the units cancel each other out, and you are left with a unitless value. Behind the scenes, the two values are computed before being divided by one another.

As a result, the same calculation can have very different results depending on the context it is used in and the units of the divisor.

Take the following example:

```css
calc(100vw / 1px)
```

The `100vw` is equal to `100%` of the width of the viewport. If the viewport is currently `1000px` wide, the calculation will return the unitless value `1000`. However, if the viewport is `500px` wide, the calculation will return the unitless value `500`.

If we replace the `1px` divisor by `1em`, we get very different results:

```css
calc(100vw / 1em)
```

If the viewport is `1000px` wide, and `1em` is equal to the browser default of `16px` at the point of calculation, the previous calculation will return `1000px / 16px` = `62.5`.

It used to be the case that you couldn't divide one typed value by another, even if the two values have units of the same type. However, the specification was updated to permit this; check for [browser compatibility](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/calc#browser_compatibility).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Values_and_units/Using_typed_arithmetic. Licence: CC BY-SA 2.5, code examples CC0.
