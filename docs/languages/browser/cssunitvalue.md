# CSSUnitValue

The **`CSSUnitValue`** interface of the [CSS Typed Object Model API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Typed_OM_API) represents values that contain a single [unit type](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Values_and_units#units).

For example, the value `42px` (a `&lt;dimension&gt;`) would be represented by a `CSSNumericValue`.

## Constructor

- `CSSUnitValue()`
  - : Creates a new `CSSUnitValue` object.

## Instance properties

- `CSSUnitValue.value`
  - : A number representing the number of units.
    For a `CSSNumericValue` representing `42px`, this would be `42`.
- `CSSUnitValue.unit` (read-only)
  - : Returns a string indicating the type of unit. For a `CSSNumericValue` representing `42px`, this would be `"px"`.

## Static methods

_Also inherits methods from its parent interface, `CSSNumericValue`._

## Instance methods

_Also inherits methods from its parent interface, `CSSNumericValue`._

## Examples

### Basic usage

The following shows a method of creating a `CSSPositionValue` from individual `CSSUnitValue` constructors.

```js
let pos = new CSSPositionValue(
  new CSSUnitValue(5, "px"),
  new CSSUnitValue(10, "px"),
);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSUnitValue. Licence: CC BY-SA 2.5, code examples CC0.
