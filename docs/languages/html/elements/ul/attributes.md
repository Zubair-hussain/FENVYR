# `<ul>` HTML unordered list element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `compact` (deprecated)
  - : This Boolean attribute hints that the list should be rendered in a compact style. The interpretation of this attribute is browser-specific. Use [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) instead: to give a similar effect as the `compact` attribute, the CSS property `line-height` can be used with a value of `80%`.
- `type` (deprecated)
  - : This attribute sets the bullet style for the list. The values defined under HTML3.2 and the transitional version of HTML 4.0/4.01 are:
    - `circle`
    - `disc`
    - `square`

    A fourth bullet type has been defined in the WebTV interface, but not all browsers support it: `triangle`.

    If not present and if no [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) `list-style-type` property applies to the element, the user agent selects a bullet type depending on the nesting level of the list.

    > [!WARNING]
    > Do not use this attribute, as it has been deprecated; use the [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) `list-style-type` property instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/ul. Licence: CC BY-SA 2.5, code examples CC0.
