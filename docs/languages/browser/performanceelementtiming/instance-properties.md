# PerformanceElementTiming: Instance properties

This interface directly defines the following properties:

- `PerformanceElementTiming.element` (read-only) (experimental)
  - : An `Element` representing the element we are returning information about.
- `PerformanceElementTiming.id` (read-only) (experimental)
  - : A string which is the [`id`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/id) of the element.
- `PerformanceElementTiming.identifier` (read-only) (experimental)
  - : A string which is the value of the [`elementtiming`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/for) attribute on the element.
- `PerformanceElementTiming.intersectionRect` (read-only) (experimental)
  - : A `DOMRectReadOnly` which is the rectangle of the element within the viewport.
- `PerformanceElementTiming.loadTime` (read-only) (experimental)
  - : A `DOMHighResTimeStamp` with the loadTime of the element.
- `PerformanceElementTiming.naturalHeight` (read-only) (experimental)
  - : An unsigned 32-bit integer (unsigned long) which is the intrinsic height of the image if this is applied to an image, 0 for text.
- `PerformanceElementTiming.naturalWidth` (read-only) (experimental)
  - : An unsigned 32-bit integer (unsigned long) which is the intrinsic width of the image if this is applied to an image, 0 for text.
- `PerformanceElementTiming.paintTime` (read-only) (experimental)
  - : Returns the `timestamp` when the rendering phase ended and the paint phase started.
- `PerformanceElementTiming.presentationTime` (read-only) (experimental)
  - : Returns the `timestamp` when the element was actually drawn on the screen.
- `PerformanceElementTiming.renderTime` (read-only) (experimental)
  - : A `DOMHighResTimeStamp` with the renderTime of the element.
- `PerformanceElementTiming.url` (read-only) (experimental)
  - : A string which is the initial URL of the resources request for images, 0 for text.

It also extends the following `PerformanceEntry` properties, qualifying and constraining them as described:

- `PerformanceEntry.duration` (read-only) (experimental)
  - : Always returns `0` as `duration` does not apply to this interface.
- `PerformanceEntry.entryType` (read-only) (experimental)
  - : Always returns `"element"`.
- `PerformanceEntry.name` (read-only) (experimental)
  - : Returns `"image-paint"` for images and `"text-paint"` for text.
- `PerformanceEntry.startTime` (read-only) (experimental)
  - : Returns the value of this entry's `renderTime` if it is not `0`, otherwise the value of this entry's `loadTime`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PerformanceElementTiming. Licence: CC BY-SA 2.5, code examples CC0.
