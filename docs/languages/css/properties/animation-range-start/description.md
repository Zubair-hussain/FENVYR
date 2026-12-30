# `animation-range-start` CSS property: Description

Allowed values for the `animation-range-start` property are `normal`, a `length-percentage`, a `<timeline-range-name>`, or a `<timeline-range-name>` followed by a `<length-percentage>`. If the `timeline-range-name` value does not include a `<length-percentage>`, the percentage defaults to `0%`.

See `animation-range` for a detailed description of the available values.

When specifying multiple comma-separated values, they apply to the animations in the order in which the `animation-name` values appear. See [Setting multiple animation property values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations/Using#setting_multiple_animation_property_values).

The `animation-range-start` is included in the `animation` shorthand as a reset-only value. This means that using the `animation` shorthand resets any previously declared `animation-range-start` value of equal or lower specificity to `normal`; the shorthand cannot be used to set a new `animation-range-start` value. When creating [CSS scroll-driven animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations), you should declare `animation-range-start` _after_ declaring any `animation` shorthand to avoid resetting the value to `normal`.

The `animation-range-start`, along with the `animation-range-end` property, can also be set using the `animation-range` shorthand.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/animation-range-start. Licence: CC BY-SA 2.5, code examples CC0.
