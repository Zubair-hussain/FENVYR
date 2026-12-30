# PerformanceMeasure

**`PerformanceMeasure`** is an _abstract_ interface for `PerformanceEntry` objects with an `entryType` of `"measure"`. Entries of this type are created by calling `performance.measure()` to add a _named_ `DOMHighResTimeStamp` (the _measure_) between two _marks_ to the browser's _performance timeline_.

## Instance properties

- `PerformanceMeasure.detail` (read-only)
  - : Contains arbitrary metadata about the measure.

This interface extends the following `PerformanceEntry` properties by qualifying/constraining the properties as follows:

- `PerformanceEntry.entryType` (read-only)
  - : Returns `"measure"`.
- `PerformanceEntry.name` (read-only)
  - : Returns the name given to the measure when it was created via a call to `performance.measure()`.
- `PerformanceEntry.startTime` (read-only)
  - : Returns a `timestamp` given to the measure when `performance.measure()` was called.
- `PerformanceEntry.duration` (read-only)
  - : Returns a `DOMHighResTimeStamp` that is the duration of the measure (typically, the measure's end mark timestamp minus its start mark timestamp).

## Instance methods

This interface has no methods.

## Examples

See the example in [Using the User Timing API](https://developer.mozilla.org/en-US/docs/Web/API/Performance_API/User_timing).

Chrome DevTools uses `performance.measure()` and in particular a structured `detail` property as part of its extensibility API that surfaces these in custom tracks in performance traces. See the example in [Performance: measure() method](https://developer.mozilla.org/en-US/docs/Web/API/Performance/measure) page and the [Chrome's extensibility API documentation](https://developer.chrome.com/docs/devtools/performance/extension#inject_your_data_with_the_user_timings_api) for more information and examples.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PerformanceMeasure. Licence: CC BY-SA 2.5, code examples CC0.
