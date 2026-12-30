# CSSMathClamp: Description

The CSS `clamp()` function takes three arguments: a minimum, preferred, and maximum value, and returns the preferred value, clamped between the minimum and maximum.

If all three arguments are absolute values, such as pixel lengths, `clamp()` is resolved to a single value at parse time, represented by the CSS Typed Object Model as a `CSSUnitValue`.
If the `clamp()` expression can't be resolved to a single value at parse time (say, because one of its arguments uses a relative unit like `vw` or `%`), the function is represented as a `CSSMathClamp` object, and the three arguments passed to `clamp()` (or to the `CSSMathClamp()` constructor) are exposed as the `lower`, `value`, and `upper` properties.

Note that `CSSMathClamp` represents the `clamp()` function, not its resolved value.
In order to determine the value of a clamped property, you need to read its computed style (for example with `getComputedStyle()`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSMathClamp. Licence: CC BY-SA 2.5, code examples CC0.
