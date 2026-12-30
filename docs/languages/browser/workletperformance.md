# WorkletPerformance

The **`WorkletPerformance`** interface of the [Performance API](https://developer.mozilla.org/en-US/docs/Web/API/Performance_API) provides high resolution timestamps to code that runs in an audio worklet.

## Instance methods

- `WorkletPerformance.now()` (experimental)
  - : Returns a `DOMHighResTimeStamp` that represents the number of milliseconds since the time origin of the window that created the worklet.

## Description

Audio worklet code gets its `WorkletPerformance` object from the `AudioWorkletGlobalScope.performance` property.
Because this property belongs to the worklet's global scope, code can call the method as `performance.now()`.

## Examples

For examples, see `AudioWorkletGlobalScope.performance` and `WorkletPerformance.now()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WorkletPerformance. Licence: CC BY-SA 2.5, code examples CC0.
