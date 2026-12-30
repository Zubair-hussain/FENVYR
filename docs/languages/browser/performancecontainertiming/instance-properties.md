# PerformanceContainerTiming: Instance properties

This interface directly defines the following properties:

- `PerformanceContainerTiming.firstRenderTime` (read-only) (experimental) (deprecated)
  - : Returns a `DOMHighResTimeStamp` representing the time of the first paint that contributed content to this container.
- `PerformanceContainerTiming.identifier` (read-only) (experimental)
  - : Returns the value of the `containertiming` attribute on the container's root element.
- `PerformanceContainerTiming.intersectionRect` (read-only) (experimental) (deprecated)
  - : Returns a `DOMRectReadOnly` representing the bounding rectangle, within the viewport, of all the content painted in the container since it was registered as a container root.
- `PerformanceContainerTiming.lastPaintedElement` (read-only) (experimental) (deprecated)
  - : Returns the `HTMLElement` that contributed the largest newly painted area in the frame that generated this entry, or `null` if there is none.
- `PerformanceContainerTiming.paintTime` (read-only) (experimental)
  - : Returns the `timestamp` when the rendering phase ended and the paint phase started.
    It is useful for comparing results across browsers.
- `PerformanceContainerTiming.presentationTime` (read-only) (experimental)
  - : Returns the `timestamp` when the container's newly painted content was actually drawn on the screen.
    The value is implementation dependent, and therefore useful primarily for comparing results from a single browser.
- `PerformanceContainerTiming.rootElement` (read-only) (experimental)
  - : Returns the `HTMLElement` that is the container root, or `null`.
    This is the element to which the [`containertiming`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/containertiming) attribute was applied.
- `PerformanceContainerTiming.size` (read-only) (experimental)
  - : Returns an integer representing the cumulative area, in square CSS pixels, of all the content painted in the container since it was registered as a container root.

These inherited `PerformanceEntry` properties are constrained as described:

- `PerformanceEntry.duration` (read-only) (experimental)
  - : Returns `0` (`duration` does not apply to this interface).
- `PerformanceEntry.entryType` (read-only) (experimental)
  - : Returns the string `"container"`.
- `PerformanceEntry.name` (read-only) (experimental)
  - : Returns the empty string (`""`).
- `PerformanceEntry.startTime` (read-only) (experimental)
  - : Returns the value of this entry's `paintTime`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PerformanceContainerTiming. Licence: CC BY-SA 2.5, code examples CC0.
