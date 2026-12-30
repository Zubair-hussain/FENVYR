# XRReferenceSpace: Instance methods

_`XRReferenceSpace` also inherits methods from `EventTarget` in addition to the following methods._

- `getOffsetReferenceSpace()`
  - : Creates and returns a new reference space object as the same type as the one on which you call the method (so, either `XRReferenceSpace` or `XRBoundedReferenceSpace`). The new reference space can be used to transform a coordinate from the reference space of the object on which the method is called into a different coordinate space. This is useful for positioning objects while rendering, and to perform the needed transforms when changing the viewer's position and/or orientation in 3D space.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XRReferenceSpace. Licence: CC BY-SA 2.5, code examples CC0.
