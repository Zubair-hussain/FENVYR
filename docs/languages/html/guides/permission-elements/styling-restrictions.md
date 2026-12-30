# Permission elements: Styling restrictions

Permission elements have several constraints on the CSS styles that can be applied to them, which fall into the following categories:

- [**Styles that invalidate the element**](#styles_that_invalidate_the_element)
  - : The element is invalidated with the reason `style_invalid` when these constraints are not met, to enforce fundamental accessibility.
- [**Styles constrained to a specific value or range**](#styles_constrained_to_a_specific_value_or_range)
  - : These constraints are applied automatically for certain properties, to aid with accessibility and enforce a certain look and feel.
- [**Styles that can be freely applied**](#styles_that_can_be_freely_applied)
  - : No constraints are applied to the properties listed in this section.
- **Styles that are ignored**
  - : Any properties not listed in the following sub-sections, or logically equivalent to a physical property listed in the following sub-sections, are ignored when set on permission elements.

### Styles that invalidate the element

A rendered permission element button is invalidated if the following constraints are not adhered to, for accessibility reasons:

- The [color contrast](https://developer.mozilla.org/en-US/docs/Web/Accessibility/Guides/Understanding_WCAG/Perceivable/Color_contrast) ratio between `color` and `background-color` must be at least 3:1.
- If `font-size` is expressed as a [relative size keyword](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-size#larger), it must resolve to a value between `small` and `xx-large`. Otherwise, its computed value must be larger than or equal to the computed value for `small` and less than or equal to the computed value for `xx-large`.

### Styles constrained to a specific value or range

The following CSS property value constraints are applied to permission elements. If an attempt is made to set these properties to values outside the listed constraints, the value is adjusted to equal the constraint (in the case of an exact value constraint) or to equal to nearest computed value upper or lower bound (in the case of a range constraint).

| Property                      | Constraint                                   |
| ----------------------------- | -------------------------------------------- |
| `appearance`     | `auto !important`                            |
| `border-width`   | `1em` or less.                               |
| `box-sizing`     | `content-box !important`                     |
| `cursor`         | `not-allowed` is treated as `pointer`        |
| `display`        | `none` is treated as `inline-block`          |
| `font-style`     | `italic` is treated as `normal`              |
| `font-weight`    | `200` or greater.                            |
| `letter-spacing` | Between `-0.05em` and `0.2em`, inclusive.    |
| `line-height`    | `normal !important`                          |
| `max-height`     | `3em` or less.                               |
| `min-height`     | `1em` or greater.                            |
| `min-width`      | The computed value of `fit-content` or less. |
| `opacity`        | `1.0`                                        |
| `outline-offset` | `0` or greater.                              |
| `text-emphasis`  | `initial !important`                         |
| `text-shadow`    | `initial !important`                         |
| `user-select`    | `none !important`                            |
| `vertical-align` | `middle !important`                          |
| `white-space`    | `nowrap !important`                          |
| `word-spacing`   | Between `0` and `0.5em`, inclusive.          |

#### Complex constraints

The following complex value constraints are also applied to permission elements:

- **Block direction padding**
  - : If the `block-size` is set to `auto`, the `padding-block-start` and `padding-block-end` (and equivalent physical properties for the current [writing mode](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/writing-mode)) are constrained to a maximum of `1em` and must be equal.
- **Inline direction padding**
  - : If the `inline-size` is set to `auto`, the `padding-inline-start` and `padding-inline-end` (and equivalent physical properties for the current [writing mode](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/writing-mode)) are constrained to a maximum of `5em` and must be equal.
- **Maximum width constraint**
  - : If the element does not have a `border-width` of at least `1`, a color contrast ratio between `color` and `background-color` of at least 3:1, and an alpha channel value of `1`, constrain its `max-width` to three times its content width or less.

### Styles that can be freely applied

The following CSS properties can be used normally:

- `font-kerning`
- `font-optical-sizing`
- `font-stretch`
- `font-synthesis-weight`
- `font-synthesis-style`
- `font-synthesis-small-caps`
- `font-feature-settings`
- `forced-color-adjust`
- `text-rendering`
- `align-self`
- `anchor-name`
- `aspect-ratio`
- `border`, `border-top`, `border-right`, `border-bottom`, and `border-left`
- `clear`
- `color-scheme`
- `contain-intrinsic-width`
- `contain-intrinsic-height`
- `container-name`
- `container-type`
- `counter-reset`, `counter-increment`, and `counter-set`
- `flex`, `flex-grow`, `flex-shrink`, and `flex-basis`
- `float`
- `height`
- `isolation`
- `justify-self`
- `left`
- `order`
- `orphans`
- `outline`, `outline-color`, and `outline-style`
- `overflow-anchor`
- `overscroll-behavior`, `overscroll-behavior-inline`, `overscroll-behavior-block`, `overscroll-behavior-x`, and `overscroll-behavior-y`
- `page`
- `position`
- `position-anchor`
- `right`
- `scroll-margin`, `scroll-margin-top`, `scroll-margin-right`, `scroll-margin-bottom`, and `scroll-margin-left`
- `scroll-padding`, `scroll-padding-top`, `scroll-padding-right`, `scroll-padding-bottom`, `scroll-padding-left`, `scroll-padding-inline-start`, `scroll-padding-block-start`, `scroll-padding-block-start`, `scroll-padding-inline-end`, and `scroll-padding-block-end`
- `text-spacing-trim`
- `text-transform`
- `top`
- `visibility`
- `x`
- `y`
- `ruby-position`
- `user-select`
- `width`
- `will-change`
- `z-index`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Permission_elements. Licence: CC BY-SA 2.5, code examples CC0.
