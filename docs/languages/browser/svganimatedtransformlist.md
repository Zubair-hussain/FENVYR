# SVGAnimatedTransformList

The **`SVGAnimatedTransformList`** interface represents attributes which take a list of numbers and which can be animated.

## Instance properties

- `baseVal` (read-only)
  - : The base value of the given attribute before applying any animations.
- `animVal` (read-only)
  - : The current animated value of the given attribute as read only `SVGTransformList`. If the given attribute is not currently being animated, then the `SVGTransformList` will have the same contents as `baseVal`. The object referenced by `animVal` will always be distinct from the one referenced by `baseVal`, even when the attribute is not animated.

## Instance methods

_The `SVGAnimatedTransformList` interface doesn't provide any specific methods._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGAnimatedTransformList. Licence: CC BY-SA 2.5, code examples CC0.
