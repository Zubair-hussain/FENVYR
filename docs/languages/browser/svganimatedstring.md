# SVGAnimatedString

The **`SVGAnimatedString`** interface represents string attributes which can be animated from each SVG declaration. You need to create SVG attribute before doing anything else, everything should be declared inside this.

## Instance properties

- `SVGAnimatedString.animVal` (read-only)
  - : A string representing the animated value of the reflected attribute value.
    If the given attribute is not currently being animated, it contains the same value as `baseVal`.
- `SVGAnimatedString.baseVal`
  - : A string representing the base value of the reflected attribute before applying any animations.

## Instance methods

_The `SVGAnimatedString` interface do not provide any specific methods._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGAnimatedString. Licence: CC BY-SA 2.5, code examples CC0.
