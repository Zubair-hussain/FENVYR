# SVGPolylineElement

The **`SVGPolylineElement`** interface provides access to the properties of `<polyline>` elements, as well as methods to manipulate them.

## Instance properties

_This interface also inherits properties from its parent, `SVGGeometryElement`._

- `SVGPolylineElement.animatedPoints` (read-only)
  - : An `SVGPointList` representing the animated value of the element's `points` attribute. If the `points` attribute is not being animated, it contains the same value as the `points` property.
- `SVGPolylineElement.points` (read-only)
  - : An `SVGPointList` representing the base (i.e., static) value of the element's `points` attribute. Modifications via the `SVGPointList` object are reflected in the `points` attribute, and vice versa.

## Instance methods

_This interface doesn't implement any specific methods, but inherits methods from its parent, `SVGGeometryElement`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGPolylineElement. Licence: CC BY-SA 2.5, code examples CC0.
