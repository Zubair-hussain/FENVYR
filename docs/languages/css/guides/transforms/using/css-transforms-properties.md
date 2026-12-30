# Using CSS transforms: CSS transforms properties

Two major properties are used to define CSS transforms: `transform` (or the individual `translate`, `rotate`, and `scale` properties) and `transform-origin`.

- `transform-origin`
  - : Specifies the position of the origin. By default, it is at the center of the element and can be moved. It is used by several transforms, like rotations, scaling or skewing, that need a specific point as a parameter.
- `transform`
  - : Specifies the transforms to apply to the element. It is a space-separated list of transforms, which are applied one after the other, as requested by the composition operation. Composite transforms are effectively applied in order from right to left.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Transforms/Using. Licence: CC BY-SA 2.5, code examples CC0.
