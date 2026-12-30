# `calc()` CSS function: Syntax

```css
/* calc(expression) */
calc(100% - 80px)

/* Expression with a CSS function */
calc(100px * sin(pi / 2))

/* Expression containing a variable */
calc(var(--hue) + 180)

/* Expression with color channels in relative colors */
lch(from aquamarine l c calc(h + 180))
```

The `calc()` function takes a single expression as its parameter, and the expression's result is used as the value for a CSS property. In this expression, the operands can be combined using the operators listed below. When the expression contains multiple operands, `calc()` uses the standard [operator precedence rules](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Scripting/Math#operator_precedence):

- `+`
  - : Adds the specified operands.
- `-`
  - : Subtracts the second operand from the first operand.
- `*`
  - : Multiplies the specified operands.
- `/`
  - : Divides the left-side operand (dividend) by the right-side operand (divisor).

All operands, except those of type `&lt;number&gt;`, must be suffixed with an appropriate unit string, such as `px`, `em`, or `%`. You can use a different unit with each operand in your expression. You may also use parentheses to establish computation order when needed.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/calc. Licence: CC BY-SA 2.5, code examples CC0.
