# XRBoundedReferenceSpace

> This is experimental.

The [WebXR Device API](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API)'s **`XRBoundedReferenceSpace`** interface describes a virtual world [reference space](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API/Geometry) which has preset boundaries. This extends `XRReferenceSpace`, which describes an essentially unrestricted space around the viewer's position. These bounds are defined using an array of points, each of which defines a vertex in a polygon inside which the user is allowed to move.

This is typically used when the XR system is capable of tracking the user's physical movement within a limited distance of their starting position. The specified bounds may, in fact, describe the shape and size of the room the user is located in, in order to let the WebXR site or application prevent the user from colliding with the walls or other obstacles in the real world. At a minimum, the boundaries indicate the area in which the XR device is capable of tracking the user's movement. See the article [Using bounded reference spaces](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API/Bounded_reference_spaces) for details on how bounded spaces work and why they're useful.

## Instance properties

_In addition to the properties of `XRReferenceSpace`, `XRBoundedReferenceSpace` includes the following:_

- `boundsGeometry` (read-only) (experimental)
  - : An array of `DOMPointReadOnly` objects, each of which defines a vertex in the polygon defining the boundaries within which the user will be required to remain. These vertices _must_ be sorted such that they move _clockwise_ around the viewer's position.

## Instance methods

_`XRBoundedReferenceSpace` inherits the methods of its parent interface, `XRReferenceSpace`. It has no further methods._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XRBoundedReferenceSpace. Licence: CC BY-SA 2.5, code examples CC0.
