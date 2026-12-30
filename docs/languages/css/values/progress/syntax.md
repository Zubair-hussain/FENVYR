# `progress()` CSS function: Syntax

```css
/* With fixed progress value */
progress(300, 0, 1000)
progress(50px, 0px, 100px)
progress(50%, 30%, 80%)

/* Unclamped return value */
progress(no-clamp 300, 0, 100)
progress(no-clamp 50px, 0px, 100px)

/* With custom property */
progress(var(--container-width), 320, 1200)

/* Inside math function */
calc((progress(var(--container-width), 20%, 80%) / 2) + 0.5)

/* Inside non-math function */
rgb(
  calc(255 * progress(var(--container-width), 320px, 1200px))
  calc(255 * progress(var(--container-width), 320px, 1200px)) 255 / 0.5
);

/* Math function inside progress() */
progress(calc(20 + 30), 0, 100)
```

### Parameters

The `progress()` function takes an optional keyword followed by three comma-separated `&lt;calc-sum>` expressions as parameters:

```plain
progress(no-clamp? <calc-sum>, <calc-sum>, <calc-sum>)
```

These are:

- `no-clamp` (optional)
  - : A keyword that stops the return value from being clamped to the range `0` to `1`. It is written before the progress value, and is not followed by a comma. See [Clamping the return value](#clamping_the_return_value).
- Progress
  - : The value to calculate the position of relative to the other two values.
- Progress start
  - : The lower progress bound.
- Progress end
  - : The upper progress bound.

### Return value

A `&lt;number>` representing the position of the progress value relative to the other two values. This is calculated as follows:

```plain
(progress - progress start) / (progress end - progress start)
```

If the progress value is in between the progress start and progress end values, the return value will be between `0` and `1`, representing a percentage.

If the `no-clamp` keyword is included, then the return value can be any number. Otherwise, the return value is clamped to the range `0` to `1`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/progress. Licence: CC BY-SA 2.5, code examples CC0.
