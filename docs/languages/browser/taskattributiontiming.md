# TaskAttributionTiming

> This is experimental.
> This is not standard.

The **`TaskAttributionTiming`** interface returns information about the work involved in a long task and its associate frame context. The frame context, also called the container, is the iframe, embed or object that is being implicated, on the whole, for a long task.

You usually work with `TaskAttributionTiming` objects when observing [long tasks](https://developer.mozilla.org/en-US/docs/Web/API/PerformanceLongTaskTiming).

`TaskAttributionTiming` inherits from `PerformanceEntry`.

## Instance properties

This interface extends the following `PerformanceEntry` properties for event timing performance entry types by qualifying them as follows:

- `PerformanceEntry.duration` (read-only) (experimental)
  - : Always returns `0`, as `duration` is not applicable for this interface.
- `PerformanceEntry.entryType` (read-only) (experimental)
  - : Always returns `taskattribution`.
- `PerformanceEntry.name` (read-only) (experimental)
  - : Always returns `"unknown"`.
- `PerformanceEntry.startTime` (read-only) (experimental)
  - : Always returns `0`.

This interface also supports the following properties:

- `TaskAttributionTiming.containerType` (read-only) (experimental) (not standard)
  - : Returns the type of frame container, one of `iframe`, `embed`, or `object`.
- `TaskAttributionTiming.containerSrc` (read-only) (experimental) (not standard)
  - : Returns the container's `src` attribute.
- `TaskAttributionTiming.containerId` (read-only) (experimental) (not standard)
  - : Returns the container's `id` attribute.
- `TaskAttributionTiming.containerName` (read-only) (experimental) (not standard)
  - : Returns the container's `name` attribute.

## Instance methods

- `TaskAttributionTiming.toJSON()` (experimental) (not standard)
  - : Returns a JSON-serializable plain object representing the `TaskAttributionTiming` object. Automatically called by `JSON.stringify()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/TaskAttributionTiming. Licence: CC BY-SA 2.5, code examples CC0.
