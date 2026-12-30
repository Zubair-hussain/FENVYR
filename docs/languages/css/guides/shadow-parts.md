# CSS shadow parts

The **CSS shadow parts** module defines the `::part()` pseudo-element that can be set on a [shadow host](https://developer.mozilla.org/en-US/docs/Glossary/Shadow_tree). Using this pseudo-element, you can enable shadow hosts to expose the selected element in the shadow tree to the outside page for styling purposes.

By default, elements in a shadow tree can be styled only within their respective shadow roots. The CSS shadow parts module enables including a [`part`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/part) attribute on `<template>` descendants that make up the custom element, exposing the shadow tree node to external styling via the `::part()` pseudo-element.

## Reference

### Selectors

- `::part()`

### HTML attributes

- [`part`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/part)
- [`exportparts`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/exportparts)

### Definitions

- Shadow tree

## Guides

- [CSS pseudo-elements](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements)
  - : Alphabetical list of pseudo-elements defined by all the CSS specifications and WebVTT

- [Web components](https://developer.mozilla.org/en-US/docs/Web/API/Web_components)
  - : Overview of the different APIs that enable creating reusable custom elements or web components.

## Related concepts

- HTML `<template>` element
- HTML `<slot>` element
- `Element.part` property
- `Element.shadowRoot` property
- `Element.attachShadow()` method
- `ShadowRoot` interface
- [CSS scoping](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scoping) module
  - `:host`
  - `:host()`
  - `:host-context()`
  - `::slotted`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Shadow_parts. Licence: CC BY-SA 2.5, code examples CC0.
