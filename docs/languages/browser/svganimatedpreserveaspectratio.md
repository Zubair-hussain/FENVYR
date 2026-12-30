# SVGAnimatedPreserveAspectRatio

The **`SVGAnimatedPreserveAspectRatio`** interface represents attributes of type `SVGPreserveAspectRatio` which can be animated.

## Instance properties

- `baseVal` (read-only)
  - : An `SVGPreserveAspectRatio` that represents the base value of the given attribute before applying any animations.
- `animVal` (read-only)
  - : An `SVGPreserveAspectRatio` that represents the current animated value of the given attribute. If the given attribute is not currently being animated, then the `SVGPreserveAspectRatio` will have the same contents as `baseVal`. The object referenced by `animVal` is always distinct from the one referenced by `baseVal`, even when the attribute is not animated.

## Instance methods

The `SVGAnimatedPreserveAspectRatio` interface do not provide any specific methods.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGAnimatedPreserveAspectRatio. Licence: CC BY-SA 2.5, code examples CC0.
