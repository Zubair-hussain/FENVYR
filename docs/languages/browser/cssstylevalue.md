# CSSStyleValue

The **`CSSStyleValue`** interface of the [CSS Typed Object Model API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Typed_OM_API) is the base class of all CSS values accessible through the Typed OM API.
An instance of this class may be used anywhere a string is expected.

## Static methods

- [`CSSStyleValue.parse()`](https://developer.mozilla.org/en-US/docs/Web/API/CSSStyleValue/parse_static)
  - : Sets a specific CSS property to the specified values and returns the first value as a `CSSStyleValue` object.
- [`CSSStyleValue.parseAll()`](https://developer.mozilla.org/en-US/docs/Web/API/CSSStyleValue/parseAll_static)
  - : Sets all occurrences of a specific CSS property to the specified value and returns an array of `CSSStyleValue` objects, each containing one of the supplied values.

## Instance methods

- `CSSStyleValue.toString()`
  - : A stringifier that returns the value formatted as a string of standard CSS text.

## Interfaces based on CSSStyleValue

- `CSSImageValue`
- `CSSKeywordValue`
- `CSSNumericValue`
- `CSSPositionValue`
- `CSSTransformValue`
- `CSSUnparsedValue`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSStyleValue. Licence: CC BY-SA 2.5, code examples CC0.
