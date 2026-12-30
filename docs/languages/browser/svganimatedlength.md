# SVGAnimatedLength

The **`SVGAnimatedLength`** interface represents attributes of type [\<length>](https://developer.mozilla.org/en-US/docs/Web/SVG/Guides/Content_type#length) which can be animated.

## Instance properties

- `baseVal` (read-only)
  - : An `SVGLength` representing the base value of the given attribute before applying any animations.
- `animVal` (read-only)
  - : If the given attribute or property is being animated,
    an `SVGLength` containing the current animated value of the attribute or property.
    If the given attribute or property is not currently being animated,
    an `SVGLength` containing the same value as `baseVal`.

## Instance methods

_This interface does not implement any specific methods._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGAnimatedLength. Licence: CC BY-SA 2.5, code examples CC0.
