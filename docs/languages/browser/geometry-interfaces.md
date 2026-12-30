# Geometry interfaces

**Geometry interfaces** is a CSS module that provides interfaces for working with 3D and 2D graphics — in particular, for working with points, rectangles, quadrilaterals and [transformation matrices](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/Matrix_math_for_the_web#transformation_matrices) (for operations that translate/move, scale, rotate, skew/shear/slant, and flip graphics, as well as for multiplying/chaining and inverting/undoing those operations).

As a web developer, you don't always use the geometry interfaces directly, but instead use other features that rely on them behind the scenes: parts of [CSS Transforms](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transforms), the [Canvas API](https://developer.mozilla.org/en-US/docs/Web/API/Canvas_API), the [WebXR Device API](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API), and (more directly) `VideoFrame.visibleRect`, `Element.getClientRects()`, and `Element.getBoundingClientRect()`.

> [!NOTE]
> The geometry interfaces are intended for other web APIs like the ones listed above, rather than as a general-purpose linear algebra library. The transformation methods, such as `DOMMatrixReadOnly.transformPoint()`, are provided for convenience and may be significantly slower than equivalent hand-written JavaScript due to internal overhead. For computation-intensive code, profile different approaches and consider using plain JavaScript objects or arrays for intermediate calculations.

## Interfaces

- `DOMMatrix`
  - : Represents a [transformation matrix](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/Matrix_math_for_the_web#transformation_matrices), for operations that translate/move, scale, rotate, skew/shear/slant, and flip graphics, as well as for multiplying/chaining and inverting/undoing those operations.
- `DOMMatrixReadOnly`
  - : Read-only version of `DOMMatrix`.
- `DOMPoint`
  - : Represents a 2D or 3D point in a coordinate system; it includes values for the coordinates in up to three dimensions, as well as an optional perspective value.
- `DOMPointReadOnly`
  - : Read-only version of `DOMPoint`.
- `DOMQuad`
  - : Represents a collection of four `DOMPoint` objects defining the corners of a [quadrilateral](https://en.wikipedia.org/wiki/Quadrilateral).
- `DOMRect`
  - : Represents the size and position of a rectangle.
- `DOMRectReadOnly`
  - : Read-only version of `DOMRect`.

## Examples

The `Path2D.addPath()` and `CanvasPattern.setTransform()` articles have examples that use some of the geometry interfaces.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Geometry_interfaces. Licence: CC BY-SA 2.5, code examples CC0.
