# `progress()` CSS function: Description

The CSS `progress()` function provides a way to calculate a progress ratio, which is useful for creating use cases such as progress bar animations, or boxes that fade in as they become wider to reveal their contents.

The simplest possible use might look like this:

```css
opacity: progress(5, 0, 10);
```

In this case, the computed value of `opacity` would be `0.5`, as 5 is mid-way between `0` and `10`.

### Clamping the return value

By default, the return value is clamped to the range `0` to `1`, so a progress value outside the progress start and end bounds returns the nearest bound:

```css
/* Computes to 1, not 1.5 */
scale: progress(15, 0, 10);

/* Computes to 0, not -0.5 */
scale: progress(-5, 0, 10);
```

Including the `no-clamp` keyword before the progress value removes this restriction, so the function extrapolates beyond the bounds instead of stopping at them:

```css
/* Computes to 1.5 */
scale: progress(no-clamp 15, 0, 10);

/* Computes to -0.5 */
scale: progress(no-clamp -5, 0, 10);
```

Note that `no-clamp` is a keyword rather than a separate parameter, so it is not followed by a comma.

### Permitted unit types

The parameters of a `progress()` function can be mathematical expressions or simple values. The values (or expression results) can be any `&lt;number>`, `&lt;dimension>`, or `&lt;percentage>` value. They can have different units, but they must all be of the same type, or else the function is invalid.

The example we saw previously is valid — all of its parameters are unitless `<number>` values:

```css
progress(5, 0, 10)
```

The next example is also valid — all of its parameters have `&lt;length>` units. Behind the scenes, the computed values are used for the calculation. Provided the `font-size` is `16px` at the point of calculation, `3em` will resolve to `48px`, which is `48%` of the way between `0px` and `100px`, so the return value will be `0.48`.

```css
progress(3em, 0px, 100px)
```

The final couple of examples in this section is not valid, however. The types do not match, so the resulting calculations do not make sense.

```css
progress(3s, 0px, 100px)
progress(3em, 0, 100)
```

### Creating unitless values

The `progress()` function outputs unitless values, therefore it can be used for the purpose of removing units from values in the same manner as the [`tan(atan2())` hack](https://dev.to/janeori/css-type-casting-to-numeric-tanatan2-scalars-582j). Note however that, due to the updates in behavior around [CSS typed arithmetic](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Values_and_units/Using_typed_arithmetic), this can also be achieved via simple division.

### Combining `progress()` with other functions and custom properties

Because `progress()` only ever returns a unitless value, it is common to combine it with another math function such as `calc()` to output the value and units you want. You can also use [CSS custom properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*) inside `progress()` functions — this makes sense, as you'll often want to set the same values in multiple places, and/or base them on custom properties set via JavaScript.

The following example calculates what percentage the viewport width is between a minimum width of `320px` and a maximum width of `1200px`. The `calc()` function is used to multiply the `progress()` return value by `600px` to convert it into a pixel value that will half of the viewport width's progress value between `320px` and `1200px`.

```css
width: calc(progress(100vw, 320px, 1200px) * 600px);
```

For example, if the viewport width is `700px`, the progress value will be calculated as `((700 - 320) / (1200 - 320))` = `0.431818`. The width will then be calculated as `0.431818 * 600px`, which equals `259.1px`.

The next example is an update of the previous one, in which we've used custom properties for the progress, progress start, and progress end values.

```css
width: calc(
  progress(
      var(--container-width),
      var(--custom-min-width),
      var(--custom-max-width)
    ) *
    var(--custom-max-width)
);
```

It is possible to use `progress()` functions to calculate individual values inside other functions and component values inside shorthand property values, provided your functions return valid types for those values.

This can result in some complex expressions. For example, here we are calculating the first two channels of an [`rgb()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/rgb) color proportionate to the same width proportion as before:

```css
background-color: rgb(
  calc(
      255 *
        progress(
          var(--container-width),
          var(--custom-min-width),
          var(--custom-max-width)
        )
    )
    calc(
      255 *
        progress(
          var(--container-width),
          var(--custom-min-width),
          var(--custom-max-width)
        )
    )
    255 / 0.5
);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/progress. Licence: CC BY-SA 2.5, code examples CC0.
