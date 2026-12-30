# CSS counter styles

The **CSS counter styles** module lets you define your own counter styles to manage the appearance of [markers](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/::marker) in lists and counters in [generated content](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Generated_content). It also enables you to extend native browser list styles with your own customizations.

While we think of counters as numbers, they are actually strings with components that can be incremented. The counter styles module defines the `@counter-style` rule with ten descriptors, which enable developers to precisely define how counters are converted into strings. This module enables defining which characters to use for the counter bullets, the prefix to put before the counter and postfix that comes after, along with how to handle negative values. The descriptors can also set a range to limit the values a counter style can handle, while also providing fallback styles for when the counter value falls outside the defined range or otherwise can't render the counter value. The module also enables defining how the counter is read out loud by speech synthesizers.

## Reference

### Properties

No properties are defined in this module

### Functions

- `symbols()`

### Data types

- [`<counter-style-name>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@counter-style#counter-style-name)
- [`<symbol>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@counter-style/symbols#values)
- [`<symbols-type>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/symbols#syntax)

### At-rules and descriptors

- `@counter-style`
  - `system`
  - `symbols`
  - `additive-symbols`
  - `negative`
  - `prefix`
  - `suffix`
  - `range`
  - `pad`
  - `speak-as`
  - `fallback`

### Interfaces

- `CSSCounterStyleRule` interface

## Guides

- [Using CSS counters](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Counter_styles/Using_counters)
  - : Describes how to use counters to number any HTML element or to perform complex counting.

## Related concepts

[CSS lists and counters](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Lists) module:

- `counter-increment` property
- `counter-reset` property
- `counter-set` property
- `list-style-type` property
- `list-style` shorthand property
- `counter()` function
- `counters()` function

[CSS pseudo-elements](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Pseudo-elements) module:

- `::after` pseudo-element
- `::before` pseudo-element
- `::marker` pseudo-element

[CSS generated content](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Generated_content) module:

- `content` property

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Counter_styles. Licence: CC BY-SA 2.5, code examples CC0.
