# CSS Typed Object Model API: CSSStyleValue Interfaces

`CSSStyleValue` is the base class through which all CSS values are expressed. Subclasses include:

- `CSSImageValue`
  - : An interface representing values for properties that take an image, for example `background-image`, `list-style-image`, or `border-image-source`.
- `CSSKeywordValue`
  - : An interface which creates an object to represent CSS keywords and other identifiers. When used where a string is expected, it will return the value of `CSSKeyword.value`.
- `CSSMathValue`
  - : A tree of subclasses representing numeric values that are more complicated than a single value and unit, including:
    - `CSSMathMax` - represents the CSS `max()` function.
    - `CSSMathMin` - represents the CSS `min()` function.
    - `CSSMathClamp` - represents the CSS `clamp()` function.
    - `CSSMathNegate` - negates the value passed into it.
    - `CSSMathInvert` - represents a CSS `calc()` value used as `calc(1 / <value>)`. This type is used internally by `div()`, to create an appropriate `CSSMathProduct`.
    - `CSSMathProduct` - represents the result obtained by calling `mul()` or `div()` on `CSSNumericValue`.
    - `CSSMathSum` - represents the result obtained by calling `add()`, `sub()`, or `toSum()` on `CSSNumericValue`.

- `CSSNumericValue`
  - : An interface representing operations that all numeric values can perform, including:
    - `CSSNumericValue.add` - Adds supplied numbers to the `CSSNumericValue`.
    - `CSSNumericValue.sub` - Subtracts supplied numbers to the `CSSNumericValue`.
    - `CSSNumericValue.mul` - Multiplies supplied numbers to the `CSSNumericValue`.
    - `CSSNumericValue.div` - Divides the `CSSNumericValue` by the supplied value, throwing an error if `0`.
    - `CSSNumericValue.min` - Returns the minimum value passed
    - `CSSNumericValue.max` - Returns the maximum value passed
    - `CSSNumericValue.equals` - Returns `true` if every value passed is the same as the `CSSNumericValue`, written with the same values and units, and `false` otherwise
    - `CSSNumericValue.to` - Converts `value` into another one with the specified _unit._
    - `CSSNumericValue.toSum`
    - `CSSNumericValue.type`
    - `CSSNumericValue.parse` - Returns a number parsed from a CSS string

- `CSSPositionValue`
  - : Represents values for properties that take a position, for example object-position.
- `CSSTransformValue`
  - : An interface representing a list of `transform` list values. They "contain" one or more `CSSTransformComponent`s, which represent individual `transform` function values.
- `CSSUnitValue`
  - : An interface representing numeric values that can be represented as a single unit, or a named number and percentage.
- `CSSUnparsedValue`
  - : Represents property values that reference [custom properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*). It consists of a list of string fragments and variable references.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSS_Typed_OM_API. Licence: CC BY-SA 2.5, code examples CC0.
