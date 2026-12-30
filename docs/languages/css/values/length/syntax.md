# `<length>` CSS type: Syntax

The `<length>` data type consists of a `&lt;number&gt;` followed by one of the units listed below. As with all CSS dimensions, there is no space between the number and the unit literal. Specifying the length unit is optional if the number is `0`.

> [!NOTE]
> Some properties allow negative `<length>` values, while others do not.

### Specified vs. computed values

The [specified value](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#specified_value) of a length (_specified length_) is represented by its quantity and unit. The [computed value](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#computed_value) of a length (_computed length_) is the specified length resolved to an absolute length, and its unit is not distinguished.

For some properties, such as `border-width`, `outline-width`, `column-rule-width`, and `outline-offset`, the computed `<length>` values are rounded to an integer number of device pixels to ensure reasonable visual display:

- A non-zero value less than 1 device pixel is rounded up.
- A value greater than 1 device pixel is rounded down to the nearest whole device pixel.

For example, on a screen with a `devicePixelRatio` of 3, `border-width: 1.5px` computes to approximately `1.33px` (rounded down from 4.5 to 4 device pixels), and `outline-width: 0.2px` computes to approximately `0.33px` (rounded up from 0.6 to 1 device pixel).

### Relative vs. absolute lengths

The `<length>` units can be relative or absolute. Relative lengths represent a measurement in terms of some other distance. Depending on the unit, this distance can be the size of a specific character, the [line height](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/line-height), or the size of the viewport. Style sheets that use relative length units can more easily scale from one output environment to another.

> [!NOTE]
> Child elements do not inherit the relative values as specified for their parent; they inherit the computed values.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/length. Licence: CC BY-SA 2.5, code examples CC0.
