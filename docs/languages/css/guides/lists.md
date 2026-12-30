# CSS lists and counters

The **CSS lists and counters** module enables styling and positioning of list item bullets and manipulating their values with a combination of strings, counters, and other features.

A list item's marker, whether a bullet symbol or ordinal counter, is its defining feature. List items are not limited to `<li>` elements nested within `<ol>` or `<ul>` elements. Rather, list items are any element with `display: list-item` set.

This module defines CSS features to set and reset a list's counters, set which [counter-styles](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Counter_styles) or symbols to use as its markers, and position those markers. It also provides developers with the ability to create customized markers.

## Reference

### Properties

- `counter-increment`
- `counter-reset`
- `counter-set`
- `list-style-image`
- `list-style-type`
- `list-style-position`
- `list-style` shorthand

There is also a `marker-side` property, which is yet to be fully defined or implemented.

### Pseudo-elements

- `::marker`

### Functions

- `counter`
- `counters`

### Data types

- [`<counter>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/content#counter)
- [`<counter-name>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/counter#counter-name)
- [`<counter-style>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/counter#counter-style)

## Guides

- [Consistent list indentation](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Lists/Indenting)
  - : Explains how to achieve consistent list indentation across different browsers.

- [Using CSS Counters](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Counter_styles/Using_counters)
  - : Explains how to use the CSS counter properties to control list counters.

## Related concepts

- [CSS counter styles](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Counter_styles)
  - `@counter-style` at-rule
  - [`<counter-style-name>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@counter-style#counter-style-name) data type
  - [`<symbol>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@counter-style/symbols#values) data type
  - `symbols()` function

- `<ol>` `start`, `reversed`, and `type` attributes
- `<ul>` `type` attribute
- `<li>` `type` and `value` attributes

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Lists. Licence: CC BY-SA 2.5, code examples CC0.
