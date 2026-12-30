# SVGAnimatedNumberList

The **`SVGAnimatedNumberList`** interface represents a list of attributes of type [\<number>](https://developer.mozilla.org/en-US/docs/Web/SVG/Guides/Content_type#number) which can be animated.

## Instance properties

- `SVGAnimatedNumberList.baseVal` (read-only)
  - : An `SVGNumberList` that represents the base value of the given attribute before applying any animations.
- `SVGAnimatedNumberList.animVal` (read-only)
  - : A read only `SVGNumberList` that represents the current animated value of the given attribute. If the given attribute is not currently being animated, then the `SVGNumberList` will have the same contents as `baseVal`. The object referenced by `animVal` will always be distinct from the one referenced by `baseVal`, even when the attribute is not animated.

## Instance methods

The `SVGAnimatedNumberList` interface do not provide any specific methods.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGAnimatedNumberList. Licence: CC BY-SA 2.5, code examples CC0.
