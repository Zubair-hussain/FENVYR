# CSSVariableReferenceValue

The **`CSSVariableReferenceValue`** interface of the [CSS Typed Object Model API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Object_Model) allows you to create a custom name for a built-in CSS value. This object functionality is sometimes called a "CSS variable" and serves the same purpose as the `var()` function. The custom name must begin with two dashes.

## Constructor

- `CSSVariableReferenceValue()`
  - : Creates a new `CSSVariableReferenceValue` object.

## Instance properties

- `CSSVariableReferenceValue.variable`
  - : Returns the custom name passed to the constructor.
- `CSSVariableReferenceValue.fallback` (read-only)
  - : Returns the built-in CSS value for the custom name.

## Instance methods

None.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSVariableReferenceValue. Licence: CC BY-SA 2.5, code examples CC0.
