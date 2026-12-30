# `calc-size()` CSS function: Syntax

```css
/* Pass a value through calc-size() */
calc-size(auto, size)
calc-size(fit-content, size)

/* Perform a calculation */
calc-size(min-content, size + 100px)
calc-size(fit-content, size / 2)

/* Calculation including a function */
calc-size(auto, round(up, size, 50px))
```

### Parameters

The `calc-size()` function's syntax is as follows:

```plain
calc-size(<calc-size-basis>, <calc-sum>)
```

The parameters are:

- `<calc-size-basis>`
  - : The value (most commonly an intrinsic size) that you want to perform a calculation on.

- `calc-sum`
  - : An expression that defines the calculation to be performed on the `<calc-size-basis>`.

### Return value

Returns a value equal to the `<calc-size-basis>` modified by the `<calc-sum>` expression. As the `<calc-size-basis>` value is an intrinsic size value, the return value is a modified intrinsic size value that behaves like the intrinsic size value input into the function.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/calc-size. Licence: CC BY-SA 2.5, code examples CC0.
