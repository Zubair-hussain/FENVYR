# NotRestoredReasonDetails

> This is experimental.

The **`NotRestoredReasonDetails`** interface of the `Performance API` represents a single reason why a navigated page was blocked from using the back/forward cache (bfcache).

An array of `NotRestoredReasonDetails` objects can be accessed via the `NotRestoredReasons.reasons` property.

## Instance properties

- `reason` (read-only) (experimental)
  - : A string describing a reason that the page was blocked from using the back/forward cache.

## Instance methods

- `toJSON()` (experimental)
  - : Returns a JSON-serializable plain object representing the `NotRestoredReasonDetails` object. Automatically called by `JSON.stringify()`.

## Examples

See [Monitoring bfcache blocking reasons](https://developer.mozilla.org/en-US/docs/Web/API/Performance_API/Monitoring_bfcache_blocking_reasons) for examples.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/NotRestoredReasonDetails. Licence: CC BY-SA 2.5, code examples CC0.
