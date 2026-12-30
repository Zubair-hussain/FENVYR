# `<ol>` HTML ordered list element: Attributes

This element also accepts the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `compact` (deprecated) (not standard)
  - : This Boolean attribute hints that the list should be rendered in a compact style. The interpretation of this attribute is browser-specific. Use [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) instead: to give a similar effect as the `compact` attribute, the CSS property `line-height` can be used with a value of `80%`.
- `reversed`
  - : This Boolean attribute specifies that the list's items are in reverse order. Items will be numbered from high to low.
- `start`
  - : An integer to start counting from for the list items. Always an Arabic numeral (1, 2, 3, etc.), even when the numbering `type` is letters or Roman numerals. For example, to start numbering elements from the letter "d" or the Roman numeral "iv," use `start="4"`.
- `type`
  - : Sets the numbering type:
    - `a` for lowercase letters
    - `A` for uppercase letters
    - `i` for lowercase Roman numerals
    - `I` for uppercase Roman numerals
    - `1` for numbers (default)

    The specified type is used for the entire list unless a different [`type`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/li#type) attribute is used on an enclosed `<li>` element.

    > [!NOTE]
    > Unless the type of the list number matters (like legal or technical documents where items are referenced by their number/letter), use the CSS `list-style-type` property instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/ol. Licence: CC BY-SA 2.5, code examples CC0.
