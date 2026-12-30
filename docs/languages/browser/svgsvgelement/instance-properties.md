# SVGSVGElement: Instance properties

_This interface also inherits properties from its parent, `SVGGraphicsElement`._

- `SVGSVGElement.x` (read-only)
  - : An `SVGAnimatedLength` corresponding to the `x` attribute of the given `<svg>` element.
- `SVGSVGElement.y` (read-only)
  - : An `SVGAnimatedLength` corresponding to the `y` attribute of the given `<svg>` element.
- `SVGSVGElement.width` (read-only)
  - : An `SVGAnimatedLength` corresponding to the `width` attribute of the given `<svg>` element.
- `SVGSVGElement.height` (read-only)
  - : An `SVGAnimatedLength` corresponding to the `height` attribute of the given `<svg>` element.
- `SVGSVGElement.viewBox` (read-only)
  - : An `SVGAnimatedRect` corresponding to the `viewBox` attribute of the given `<svg>` element.
- `SVGSVGElement.preserveAspectRatio` (read-only)
  - : An `SVGAnimatedPreserveAspectRatio` corresponding to the `preserveAspectRatio` attribute of the given `<svg>` element.
- `SVGSVGElement.pixelUnitToMillimeterX` (read-only) (deprecated)
  - : A float representing the size of the pixel unit (as defined by CSS2) along the x-axis of the viewport, which represents a unit somewhere in the range of 70dpi to 120dpi, and, on systems that support this, might actually match the characteristics of the target medium. On systems where it is impossible to know the size of a pixel, a suitable default pixel size is provided.
- `SVGSVGElement.pixelUnitToMillimeterY` (read-only) (deprecated)
  - : A float representing the size of a pixel unit along the y-axis of the viewport.
- `SVGSVGElement.screenPixelToMillimeterX` (read-only) (deprecated)
  - : User interface (UI) events in DOM Level 2 indicate the screen positions at which the given UI event occurred. When the browser actually knows the physical size of a "screen unit", this float attribute will express that information; otherwise, user agents will provide a suitable default value (such as `.28mm`).
- `SVGSVGElement.screenPixelToMillimeterY` (read-only) (deprecated)
  - : Corresponding size of a screen pixel along the y-axis of the viewport.
- `SVGSVGElement.useCurrentView` (read-only) (deprecated) (not standard)
  - : The initial view (i.e., before magnification and panning) of the current innermost SVG document fragment can be either the "standard" view, i.e., based on attributes on the `<svg>` element such as `viewBox` or on a "custom" view (i.e., a hyperlink into a particular `<view>` or other element). If the initial view is the "standard" view, then this attribute is `false`. If the initial view is a "custom" view, then this attribute is `true`.
- `SVGSVGElement.currentView` (read-only) (deprecated) (not standard)
  - : An `SVGViewSpec` defining the initial view (i.e., before magnification and panning) of the current innermost SVG document fragment. The meaning depends on the situation: If the initial view was a "standard" view, then:
    - the values for `viewBox`, `preserveAspectRatio`, and `zoomAndPan` within `currentView` will match the values for the corresponding DOM attributes that are on `SVGSVGElement` directly
    - the value for `transform` within `currentView` will be `null`

    If the initial view was a link into a `<view>` element, then:
    - the values for `viewBox`, `preserveAspectRatio`, and `zoomAndPan` within `currentView` will correspond to the corresponding attributes for the given `<view>` element
    - the value for `transform` within `currentView` will be `null`

    If the initial view was a link into another element (i.e., other than a `<view>`), then:
    - the values for `viewBox`, `preserveAspectRatio`, and `zoomAndPan` within `currentView` will match the values for the corresponding DOM attributes that are on `SVGSVGElement` directly for the closest ancestor `<svg>` element
    - the values for `transform` within `currentView` will be `null`

    If the initial view was a link into the SVG document fragment using an SVG view specification fragment identifier (i.e., `#svgView(…)`), then:
    - the values for `viewBox`, `preserveAspectRatio`, `zoomAndPan`, and `transform` within `currentView` will correspond to the values from the SVG view specification fragment identifier

- `SVGSVGElement.currentScale`
  - : On an outermost `<svg>` element, this float attribute indicates the current scale factor relative to the initial view to take into account user magnification and panning operations. DOM attributes `currentScale` and `currentTranslate` are equivalent to the 2×3 matrix `[a b c d e f] = [currentScale 0 0 currentScale currentTranslate.x currentTranslate.y]`. If "magnification" is enabled (i.e., `zoomAndPan="magnify"`), then the effect is as if an extra transformation were placed at the outermost level on the SVG document fragment (i.e., outside the outermost `<svg>` element).
- `SVGSVGElement.currentTranslate` (read-only)
  - : A `DOMPointReadOnly` representing the translation factor that takes into account user "magnification" corresponding to an outermost `<svg>` element. The behavior is undefined for `<svg>` elements that are not at the outermost level.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGSVGElement. Licence: CC BY-SA 2.5, code examples CC0.
