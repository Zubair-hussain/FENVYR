# PerformanceMark

**`PerformanceMark`** is an interface for `PerformanceEntry` objects with an `entryType` of `"mark"`.

Entries of this type are typically created by calling `performance.mark()` to add a _named_ `DOMHighResTimeStamp` (the _mark_) to the browser's performance timeline. To create a performance mark that isn't added to the browser's performance timeline, use the constructor.

## Constructor

- `PerformanceMark()`
  - : Creates a new `PerformanceMark` object that isn't added to the browser's performance timeline.

## Instance properties

- `PerformanceMark.detail` (read-only)
  - : Contains arbitrary metadata about the measure.

This interface extends the following `PerformanceEntry` properties by qualifying/constraining the properties as follows:

- `PerformanceEntry.entryType` (read-only)
  - : Returns `"mark"`.
- `PerformanceEntry.name` (read-only)
  - : Returns the name given to the mark when it was created via a call to `performance.mark()`.
- `PerformanceEntry.startTime` (read-only)
  - : Returns the `DOMHighResTimeStamp` when `performance.mark()` was called.
- `PerformanceEntry.duration` (read-only)
  - : Returns `0`. (A mark has no _duration_.)

## Instance methods

This interface has no methods.

## Examples

See the example in [Using the User Timing API](https://developer.mozilla.org/en-US/docs/Web/API/Performance_API/User_timing).

Chrome DevTools uses `performance.mark()` and in particular a structured `detail` property as part of its extensibility API that surfaces these in custom tracks in performance traces. See the example in [Performance: mark() method](https://developer.mozilla.org/en-US/docs/Web/API/Performance/mark) page and the [Chrome's extensibility API documentation](https://developer.chrome.com/docs/devtools/performance/extension#inject_your_data_with_the_user_timings_api) for more information and examples.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PerformanceMark. Licence: CC BY-SA 2.5, code examples CC0.
