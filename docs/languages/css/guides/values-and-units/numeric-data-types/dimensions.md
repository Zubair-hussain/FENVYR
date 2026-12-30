# Numeric data types: Dimensions

A `&lt;dimension&gt;` is a `<number>` with a unit attached to it, for example `45deg`, `100ms`, or `10px`. The attached unit identifier is case insensitive. There is never a space or any other characters between the number and the unit identifier: i.e., `1 cm` is not valid.

CSS uses dimensions to specify:

- `&lt;length&gt;` (Distance units)
- `angle`
- `&lt;time&gt;`
- `&lt;frequency&gt;`
- `&lt;flex&gt;`
- `resolution`

These are all covered in subsections below.

### Distance units

Where a distance unit, also known as a length, is allowed as a value for a property, this is described as the `&lt;length&gt;` type. There are two types of lengths in CSS: relative and absolute. Relative length units specify a length in relation to something else.

There are two types of relative lengths: font-relative lengths and viewport-percentage lengths. These both come in two types. Font-relative length units are either local font-relative or root font-relative. Viewport percentage lengths are either relative to the viewport height or width size or, as defined in the [CSS Containment module](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment), relative to a [container](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries#container_query_length_units).

#### Local font-relative lengths

Local font-relative lengths are relative to the "local" font size or line height, specifying a length in relation to a computed size of a feature of the [element](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements) itself, or relative to the element's inherited value in the case of a circular reference, such as the `em` value for a `font-size` property or a `lh` value for a `line-height` property.
For example, `em` is relative to the font size on the element and `ex` is relative to the x-height of the element's font.

| Unit  | Relative to                                                                                                                            |
| ----- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `cap` | Cap height (the nominal height of capital letters) of the element's font.                                                              |
| `ch`  | Average character advance of a narrow glyph in the element's font, as represented by the "0" (ZERO, U+0030) glyph.                     |
| `em`  | Font size of the element's font.                                                                                                       |
| `ex`  | x-height of the element's font.                                                                                                        |
| `ic`  | Average character advance of a full-width glyph in the element's font, as represented by the "水" (CJK water ideograph, U+6C34) glyph. |
| `lh`  | Line height of the element.                                                                                                            |

#### Root font-relative lengths

Root font-relative lengths specify a length in relation to the element's [root element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/:root) ancestor, such as `<HTML>` or `<SVG>`.
For example, `rem` is relative to the font size on the root element and `rex` is the x-height of the root element's font.

| Unit   | Relative to                                                                                                                                 |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `rcap` | Cap height (the nominal height of capital letters) of the root element's font.                                                              |
| `rch`  | Average character advance of a narrow glyph in the root element's font, as represented by the "0" (ZERO, U+0030) glyph.                     |
| `rem`  | Font size of the root element's font.                                                                                                       |
| `rex`  | x-height of the root element's font.                                                                                                        |
| `ric`  | Average character advance of a full-width glyph in the root element's font, as represented by the "水" (CJK water ideograph, U+6C34) glyph. |
| `rlh`  | Line height of the root element.                                                                                                            |

#### Viewport units

Viewport unit lengths specify a length relative to the dimensions of the [viewport](https://developer.mozilla.org/en-US/docs/Glossary/Viewport).
For example, `vw` is relative to the width of the viewport and `vh` is relative to the height of the viewport.

| Unit   | Relative to                                                                                                |
| ------ | ---------------------------------------------------------------------------------------------------------- |
| `dvh`  | 1% of the [dynamic](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/length#dynamic_viewport_units) viewport's height. |
| `dvw`  | 1% of the [dynamic](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/length#dynamic_viewport_units) viewport's width.  |
| `lvh`  | 1% of the [large](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/length#large_viewport_units) viewport's height.     |
| `lvw`  | 1% of the [large](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/length#large_viewport_units) viewport's width.      |
| `svh`  | 1% of the [small](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/length#small_viewport_units) viewport's height.     |
| `svw`  | 1% of the [small](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/length#small_viewport_units) viewport's width.      |
| `vb`   | 1% of viewport's size in the root element's [block axis](https://developer.mozilla.org/en-US/docs/Glossary/Flow_relative_values).       |
| `vh`   | 1% of viewport's height.                                                                                   |
| `vi`   | 1% of viewport's size in the root element's [inline axis](https://developer.mozilla.org/en-US/docs/Glossary/Flow_relative_values).      |
| `vmax` | 1% of viewport's larger dimension.                                                                         |
| `vmin` | 1% of viewport's smaller dimension.                                                                        |
| `vw`   | 1% of viewport's width.                                                                                    |

#### Container units

Container query length units specify a length relative to the dimensions of a [query container](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries).
For example, `cqw` is relative to the width of the query container and `cqh` is relative to the height of the query container.

| Unit    | Relative to                           |
| ------- | ------------------------------------- |
| `cqb`   | 1% of a query container's block size  |
| `cqh`   | 1% of a query container's height      |
| `cqi`   | 1% of a query container's inline size |
| `cqmax` | The larger value of `cqi` or `cqb`    |
| `cqmin` | The smaller value of `cqi` or `cqb`   |
| `cqw`   | 1% of a query container's width       |

### Absolute length units

Absolute length units are fixed to a physical length: either an inch or a centimeter. Many of these units are therefore more useful when the output is a fixed size media, such as print. For example, `mm` is a physical millimeter, 1/10th of a centimeter.

| Unit | Name                | Equivalent to       |
| ---- | ------------------- | ------------------- |
| `cm` | Centimeters         | 1cm = 96px/2.54     |
| `in` | Inches              | 1in = 2.54cm = 96px |
| `mm` | Millimeters         | 1mm = 1/10th of 1cm |
| `pc` | Picas               | 1pc = 1/6th of 1in  |
| `pt` | Points              | 1pt = 1/72th of 1in |
| `px` | Pixels              | 1px = 1/96th of 1in |
| `Q`  | Quarter-millimeters | 1Q = 1/40th of 1cm  |

When including a length value, if the length is `0`, the unit identifier is not required. Otherwise, the unit identifier is required, is case insensitive, and must come immediately after the numeric part of the value, with no space in-between.

#### Angle units

Angle values are represented by the type `angle` and accept the following values:

| Unit   | Name     | Description                              |
| ------ | -------- | ---------------------------------------- |
| `deg`  | Degrees  | There are 360 degrees in a full circle.  |
| `grad` | Gradians | There are 400 gradians in a full circle. |
| `rad`  | Radians  | There are 2π radians in a full circle.   |
| `turn` | Turns    | There is 1 turn in a full circle.        |

#### Time units

Time values are represented by the type `&lt;time&gt;`. When including a time value, the unit identifier — the `s` or `ms` — is required. It accepts the following values.

| Unit | Name         | Description                               |
| ---- | ------------ | ----------------------------------------- |
| `ms` | Milliseconds | There are 1,000 milliseconds in a second. |
| `s`  | Seconds      |                                           |

#### Frequency units

Frequency values are represented by the type `&lt;frequency&gt;`. It accepts the following values.

| Unit  | Name      | Description                                      |
| ----- | --------- | ------------------------------------------------ |
| `Hz`  | Hertz     | Represents the number of occurrences per second. |
| `kHz` | KiloHertz | A kiloHertz is 1000 Hertz.                       |

`1Hz`, which can also be written as `1hz` or `1HZ`, is one cycle per second.

#### Flex units

Flex units are represented by the type `&lt;flex&gt;`. It accepts the following value.

| Unit | Name | Description                                          |
| ---- | ---- | ---------------------------------------------------- |
| `fr` | Flex | Represents a flexible length within a grid container |

#### Resolution units

Resolution units are represented by the type `resolution`. They represent the size of a single dot in a graphical representation, such as a screen, by indicating how many of these dots fit in a CSS inch, centimeter, or pixel. It accepts the following values:

| Unit        | Description          |
| ----------- | -------------------- |
| `dpcm`      | Dots per centimeter. |
| `dpi`       | Dots per inch.       |
| `dppx`, `x` | Dots per px unit.    |

### Percentages

A `&lt;percentage&gt;` is a type that represents a fraction of some other value.

Percentage values are always relative to another quantity, for example a length. Each property that allows percentages also defines the quantity to which the percentage refers. This quantity can be a value of another property of the same element, the value of a property of an ancestor element, a measurement of a containing block, or something else.

As an example, if you specify the `width` of a box as a percentage, it refers to the percentage of the box's parent's computed width:

```css
.box {
  width: 50%;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Values_and_units/Numeric_data_types. Licence: CC BY-SA 2.5, code examples CC0.
