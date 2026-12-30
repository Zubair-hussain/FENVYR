# `random()` CSS function: Syntax

```css
/* Basic usage */
random(0, 100)
random(10px, 500px)
random(0deg, 360deg)

/* With step interval */
random(0, 100, 10)
random(0rad, 1turn, 30deg)

/* With <random-key> */
random(auto, 0, 360)
random(element-scoped, 0s, 5s)
random(property-scoped, 0s, 5s)
random(property-index-scoped, 0s, 5s)
random(--unique-base, 400px, 100px)
random(fixed 0.5, 1em, 40vw)
random(--unique-base property-scoped, 100dpi, 300dpi)

/* With <random-key> and step interval */
random(property-scoped, 0deg, 360deg, 45deg)
random(--my-base, 1em, 3rem, 2px)
```

### Parameters

The `random(seed, min, max, step)` function accepts two to four comma-separated expressions as its parameters.

- `random-key` (optional)
  - : Controls which `random()` functions in the document will share a random base value, or _seed_, and which will get distinct values.

- `<calc-sum>, <calc-sum>`
  - : Defines the minimum and maximum values, respectively, specified as `<number>`, `<dimension>`, or `<percentage>` values, or calculations resolving to one of these types. Both values must be resolvable to the same [data type](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Data_types). If the maximum is less than the minimum, the function will return the first `<calc-sum>` value.

- `<calc-sum>` (optional)
  - : Specifies a step interval. If specified, the returned value will be the minimum value or the minimum plus a multiple of the step, up to (but not exceeding) the maximum. Must be the same data type as the minimum and maximum values.

### Return value

Returns a random `<number>`, `<dimension>`, or `<percentage>` between the minimum and maximum range values, inclusive, in the same type as the `<calc-sum>` parameters.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/random. Licence: CC BY-SA 2.5, code examples CC0.
