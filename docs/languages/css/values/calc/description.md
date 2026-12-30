# `calc()` CSS function: Description

There are a few points to note about `calc()`, which are detailed in the sections below.

### Resulting values

The `calc()` function must stand in place of a full CSS value of one of the following types:

- `&lt;length&gt;`
- `&lt;frequency&gt;`
- `angle`
- `&lt;time&gt;`
- `&lt;flex&gt;`
- `resolution`
- `&lt;percentage&gt;`
- `&lt;number&gt;`
- `&lt;integer&gt;`
- One of the mixed types like `&lt;length-percentage&gt;`

`calc()` cannot only replace the numeric part of percentage values, length values, etc., without also replacing the unit after it. For example, `calc(100 / 4)%` is invalid, while `calc(100% / 4)` is valid.

The resulting value of `calc()` must be compatible with the context in which it is used. For example, `margin: calc(1px + 2px)` is valid, but `margin: calc(1 + 2)` is not: it is equivalent to specifying `margin: 3`, which results in the property being ignored.

When an `&lt;integer&gt;` is expected, the `calc()` expression can also evaluate to a `<number>`, which gets rounded to the nearest integer. So, `calc(1.4)` will result in a value of `1`. If the fractional part of the value is exactly `0.5`, the value is rounded towards positive infinity. For example, `calc(1.5)` will result in a value of `2`, while `calc(-1.5)` will round to `-1`.

`calc()` performs floating point math following the IEEE-754 standard, which results in some considerations concerning the `infinity` and `NaN` values. For more details on how constants are serialized, see the `calc-keyword` page.

### Input considerations

- `calc()` cannot perform calculations on [intrinsic size values](https://developer.mozilla.org/en-US/docs/Glossary/Intrinsic_Size) such as `auto` and `fit-content`. Use the `calc-size()` function instead.
- The `*` and `/` operators do not require whitespace, but adding it for consistency is recommended.
- It is permitted to nest `calc()` functions, in which case, the inner ones are treated as simple parentheses.
- Math expressions involving percentages for widths and heights on table columns, table column groups, table rows, table row groups, and table cells in both auto and fixed layout tables _may_ be treated as if `auto` is specified.
- See `&lt;calc-sum&gt;` for more information on the syntax of `+` and `-` expressions.

### CSS typed arithmetic

When using `calc()` to multiply values, using the `*` operator, only one value can contain a unit. Calculations like `200px * 4px` are not supported as 800px<sup>2</sup> is meaningless in CSS.

Inversely, `200px / 4px` resolves to `50`, which does make sense in CSS. Therefore, when using the `calc()` function to divide numbers, using the `/` operator, [supporting browsers](#browser_compatibility) allow units on both sides of the operand, provided they are of the same data type. For example, `100vw / 1px` is valid and results in a unitless value.

The quotient can then be used in the values of properties or functions that accept a `number` as a value or parameter, or converted into a different data type by multiplying it by a typed value.

For a full explanation of typed arithmetic in CSS, along with examples, see [Using CSS typed arithmetic](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Values_and_units/Using_typed_arithmetic).

### Support for computing color channels in relative colors

The `calc()` function can be used to manipulate color channels directly within the context of [relative colors](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Colors/Using_relative_colors). This allows for dynamic adjustments of color channels in color models such as [`rgb()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/rgb), [`hsl()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/hsl), and [`lch()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/lch).

The relative color syntax defines several color-channel keywords, each of which represents the value of the color channel as a `&lt;number&gt;` (see [Channel values resolve to `<number>` values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Colors/Using_relative_colors#channel_values_resolve_to_number_values) for more information). The `calc()` function can use these color-channel keywords to perform dynamic adjustments on the color channels, for example, `calc(r + 10)`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/calc. Licence: CC BY-SA 2.5, code examples CC0.
