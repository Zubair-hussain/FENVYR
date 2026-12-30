# CSS Typed Object Model API: Interfaces

### `CSSStyleValue`

The `CSSStyleValue` interface of the CSS Typed Object Model API is the base class of all CSS values accessible through the Typed OM API. An instance of this class may be used anywhere a string is expected.

- `CSSStyleValue.parse()`
  - : Method that allows `CSSNumericValue` to be constructed from a CSS string. It sets a specific CSS property to the specified values and returns the first value as a `CSSStyleValue` object.
- `CSSStyleValue.parseAll()`
  - : Method that sets all occurrences of a specific CSS property to the specified value and returns an array of `CSSStyleValue` objects, each containing one of the supplied values.

### `StylePropertyMap`

The `StylePropertyMap` interface of the CSS Typed Object Model API provides a representation of a CSS declaration block that is an alternative to `CSSStyleDeclaration`.

- `StylePropertyMap.set()`
  - : Method that changes the CSS declaration with the given property to the value given.
- `StylePropertyMap.append()`
  - : Method that adds a new CSS declaration to the `StylePropertyMap` with the given property and value.
- `StylePropertyMap.delete()`
  - : Method that removes the CSS declaration with the given property from the `StylePropertyMap`.
- `StylePropertyMap.clear()`
  - : Method that removes all declarations in the `StylePropertyMap`.

### `CSSUnparsedValue`

The `CSSUnparsedValue` interface of the CSS Typed Object Model API represents property values that reference custom properties. It consists of a list of string fragments and variable references.

- `CSSUnparsedValue()` constructor
  - : Creates a new `CSSUnparsedValue` object which represents property values that reference custom properties.
- `CSSUnparsedValue.entries()`
  - : Method returning an array of a given object's own enumerable property `[key, value]` pairs in the same order as that provided by a `for...in` loop (the difference being that a for-in loop enumerates properties in the prototype chain as well).
- `CSSUnparsedValue.forEach()`
  - : Method executing a provided function once for each element of the `CSSUnparsedValue`.
- `CSSUnparsedValue.keys()`
  - : Method returning a new _array iterator_ object that contains the keys for each index in the array.

### `CSSKeywordValue` Serialization

The `CSSKeywordValue` interface of the CSS Typed Object Model API creates an object to represent CSS keywords and other identifiers.

- `CSSKeywordValue()` constructor
  - : Constructor creates a new `CSSKeywordValue()` object which represents CSS keywords and other identifiers.
- `CSSKeywordValue.value()`
  - : Property of the `CSSKeywordValue` interface returning or setting the value of the `CSSKeywordValue`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSS_Typed_OM_API. Licence: CC BY-SA 2.5, code examples CC0.
