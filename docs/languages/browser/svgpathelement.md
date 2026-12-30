# SVGPathElement

The **`SVGPathElement`** interface corresponds to the `<path>` element.

> [!NOTE]
> In SVG 2 the `getPathSegAtLength()` and `createSVGPathSeg*` methods were removed and the `pathLength` property and the `getTotalLength()` and `getPointAtLength()` methods were moved to `SVGGeometryElement`.

## Instance properties

_This interface inherits properties from its parent, `SVGGeometryElement`._

- `SVGPathElement.pathLength` (read-only)
  - : This property reflects the `pathLength` attribute.

## Instance methods

_This interface also inherits methods from its parent, `SVGGeometryElement`._

- `SVGPathElement.getPathData()` (experimental)
  - : Returns the sequence of path segments that corresponds to the path data, optionally normalizing the values and segment types.
- `SVGPathElement.getPointAtLength()`
  - : Returns the point at a given distance along the path.
- `SVGPathElement.getTotalLength()`
  - : Returns the user agent's computed value for the total length of the path in user units.
- `SVGPathElement.setPathData()` (experimental)
  - : Sets the sequence of path segments as the new path data.
- `SVGPathElement.getPathSegmentAtLength()` (experimental)
  - : Returns the segment at a given distance along the path.

### Deprecated methods

- `SVGPathElement.getPathSegAtLength()` (deprecated) (not standard)
  - : Returns an unsigned long representing the index within the `pathSegList` utilizing the user agent's distance-along-a-path algorithm.
- `SVGPathElement.createSVGPathSegClosePath()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegClosePath` object.
- `SVGPathElement.createSVGPathSegMovetoAbs()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegMovetoAbs` object.
- `SVGPathElement.createSVGPathSegMovetoRel()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegMovetoRel` object.
- `SVGPathElement.createSVGPathSegLinetoAbs()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegLinetoAbs` object.
- `SVGPathElement.createSVGPathSegLinetoRel()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegLinetoRel` object.
- `SVGPathElement.createSVGPathSegCurvetoCubicAbs()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegCurvetoCubicAbs` object.
- `SVGPathElement.createSVGPathSegCurvetoCubicRel()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegCurvetoCubicRel` object.
- `SVGPathElement.createSVGPathSegCurvetoQuadraticAbs()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegCurvetoQuadraticAbs` object.
- `SVGPathElement.createSVGPathSegCurvetoQuadraticRel()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegCurvetoQuadraticRel` object.
- `SVGPathElement.createSVGPathSegArcAbs()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegArcAbs` object.
- `SVGPathElement.createSVGPathSegArcRel()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegArcRel` object.
- `SVGPathElement.createSVGPathSegLinetoHorizontalAbs()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegLinetoHorizontalAbs` object.
- `SVGPathElement.createSVGPathSegLinetoHorizontalRel()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegLinetoHorizontalRel` object.
- `SVGPathElement.createSVGPathSegLinetoVerticalAbs()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegLinetoVerticalAbs` object.
- `SVGPathElement.createSVGPathSegLinetoVerticalRel()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegLinetoVerticalRel` object.
- `SVGPathElement.createSVGPathSegCurvetoCubicSmoothAbs()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegCurvetoCubicSmoothAbs` object.
- `SVGPathElement.createSVGPathSegCurvetoCubicSmoothRel()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegCurvetoCubicSmoothRel` object.
- `SVGPathElement.createSVGPathSegCurvetoQuadraticSmoothAbs()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegCurvetoQuadraticSmoothAbs` object.
- `SVGPathElement.createSVGPathSegCurvetoQuadraticSmoothRel()` (deprecated) (not standard)
  - : Returns a stand-alone, parentless `SVGPathSegCurvetoQuadraticSmoothRel` object.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGPathElement. Licence: CC BY-SA 2.5, code examples CC0.
