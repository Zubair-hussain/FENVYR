# Using CSS math functions: Advanced CSS Math Functions

When laying out and styling DOM elements, the four basic math functions `calc()`, `min()`, `max()`, and `clamp()` are often sufficient. However, for advanced uses like mathematics learning materials, 3D visualizations, or CSS animations, you may consider using:

- [Stepped value functions](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions#stepped_value_functions)
  - `round()`: calculates a **value given a rounding strategy**
  - `mod()`: calculates the **remainder** of a division operation with the **same sign as the divisor**
  - `rem()`: calculates the **remainder** of a division operation with the **same sign as the dividend**
- [Trigonometric functions](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions#trigonometric_functions)
  - `sin()`: calculates the **trigonometric sine** of a number
  - `cos()`: calculates the **trigonometric cosine** of a number
  - `tan()`: calculates the **trigonometric tangent** of a number
  - `asin()`: calculates the **trigonometric inverse** sine of a number
  - `acos()`: calculates the **trigonometric inverse** cosine of a number
  - `atan()`: calculates the **trigonometric inverse** tangent of a number
  - `atan2()`: calculates the **trigonometric inverse** tangent given two numbers
- [Exponential functions](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions#exponential_functions)
  - `pow()`: calculates a number **raised to the power** of another number
  - `sqrt()`: calculates the **square root** of a number
  - `hypot()`: calculates the **square root of the sum of the squares** of the given numbers
  - `log()`: calculates the **logarithm** of a number (with `e` as the default base)
  - `exp()`: calculates **`e` raised to the power** of another number
- [Sign functions](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions#sign-related_functions)
  - `abs()`: calculates the **absolute value** of a number
  - `sign()`: calculates the **sign (positive, negative, or zero)** of a number

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Values_and_units/Using_math_functions. Licence: CC BY-SA 2.5, code examples CC0.
