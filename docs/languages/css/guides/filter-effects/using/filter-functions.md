# Using filter effects: Filter functions

The CSS filter effects module provides 10 `filter-function` functions, as well as the ability to define an almost endless array of effects using SVG filters applied via a `url()` reference.

The following table lists the 10 filter functions, along with their value types, the minimum valid value if applicable, the largest value that creates an effect, and the initial value used for [interpolation](https://developer.mozilla.org/en-US/docs/Glossary/Interpolation).

| Filter function                                             | Parameter type                                                     | Min value | Max effect | Default value (no effect) |
| ----------------------------------------------------------- | ------------------------------------------------------------------ | --------- | ---------- | ------------------------- |
| `blur()`               | `&lt;length&gt;`                                      | `0`       |            | `0`                       |
| `brightness()`   | `&lt;number&gt;` or `&lt;percentage&gt;` | `0`       |            | `1` or `100%`             |
| `contrast()`       | `&lt;length&gt;`                                      | `0`       |            | `1` or `100%`             |
| `drop-shadow()` | `<shadow>`                                                         |           |            | `0 0 0 currentColor`      |
| `grayscale()`     | `&lt;number&gt;` or `&lt;percentage&gt;` | `0`       | `100%`     | `0` or `0%`               |
| `hue-rotate()`   | `angle`                                               |           |            | `0deg`                    |
| `invert()`           | `&lt;number&gt;` or `&lt;percentage&gt;` | `0`       | `100%`     | `0` or `0%`               |
| `opacity()`         | `&lt;number&gt;` or `&lt;percentage&gt;` | `0`       | `100%`     | `1` or `100%`             |
| `saturate()`       | `&lt;number&gt;` or `&lt;percentage&gt;` | `0`       |            | `100%`                    |
| `sepia()`             | `&lt;number&gt;` or `&lt;percentage&gt;` | `0`       | `100%`     | `0%`                      |

The minimum value allowed is included for filter functions that have a minimum value. Including a value less than the minimum value for any filter function invalidates the entire property declaration, not just the offending filter function in the comma-separated list.

The maximum effect value can be exceeded. Including a value greater than the listed maximum value is valid, but it does not increase the effect over the listed maximum value. In other words, the effect on the element will look the same as when the maximum effect value is set. For example, setting `sepia(400%)` in the [sepia example](#applying_sepia_filter_effect) will produce the same effect as `sepia(100%)`, the maximum value.

The default value is a value that creates no effect. While these values create no effect, they provide the initial interpolation values and offer an example of how the value can be set. These default values provide a gauge between the minimum value allowed and the maximum effect value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Filter_effects/Using. Licence: CC BY-SA 2.5, code examples CC0.
