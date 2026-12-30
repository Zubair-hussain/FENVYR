# DOMQuad

A `DOMQuad` is a collection of four `DOMPoint`s defining the corners of an arbitrary quadrilateral. Returning `DOMQuad`s lets `getBoxQuads()` return accurate information even when arbitrary 2D or 3D transforms are present. It has a handy `bounds` attribute returning a `DOMRectReadOnly` for those cases where you just want an axis-aligned bounding rectangle.

## Constructor

- `DOMQuad()`
  - : Creates a new `DOMQuad` object.

## Instance properties

- `DOMQuad.p1` (read-only)
  - : A `DOMPoint` representing one corner of the `DOMQuad`.
- `DOMQuad.p2` (read-only)
  - : A `DOMPoint` representing one corner of the `DOMQuad`.
- `DOMQuad.p3` (read-only)
  - : A `DOMPoint` representing one corner of the `DOMQuad`.
- `DOMQuad.p4` (read-only)
  - : A `DOMPoint` representing one corner of the `DOMQuad`.

## Static methods

- `DOMQuad.fromQuad()`
  - : Returns a new `DOMQuad` object based on the provided set of coordinates in the shape of another `DOMQuad` object.
- `DOMQuad.fromRect()`
  - : Returns a new `DOMQuad` object based on the provided set of coordinates in the shape of a `DOMRect` object.

## Instance methods

- `DOMQuad.getBounds()`
  - : Returns a `DOMRect` object with the coordinates and dimensions of the `DOMQuad` object.
- `DOMQuad.toJSON()`
  - : Returns a JSON-serializable plain object representing the `DOMQuad` object. Automatically called by `JSON.stringify()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DOMQuad. Licence: CC BY-SA 2.5, code examples CC0.
