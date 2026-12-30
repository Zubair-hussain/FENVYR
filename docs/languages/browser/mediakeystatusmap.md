# MediaKeyStatusMap

The **`MediaKeyStatusMap`** interface of the [Encrypted Media Extensions API](https://developer.mozilla.org/en-US/docs/Web/API/Encrypted_Media_Extensions_API) is a read-only map of media key statuses by key IDs.

## Instance properties

- `MediaKeyStatusMap.size` (read-only)
  - : Returns the number of key/value pairs in the status map.

## Instance methods

- `MediaKeyStatusMap.entries()`
  - : Returns a new `Iterator` object containing an array of `[key, value]` for each element in the status map, in insertion order.
- `MediaKeyStatusMap.forEach()`
  - : Calls `callback` once for each key-value pair in the status map, in insertion order. If `argument` is present it will be passed to the callback.
- `MediaKeyStatusMap.get()`
  - : Returns the value associated with the given key, or `undefined` if there is none.
- `MediaKeyStatusMap.has()`
  - : Returns a boolean asserting whether a value has been associated with the given key.
- `MediaKeyStatusMap.keys()`
  - : Returns a new `Iterator` object containing keys for each element in the status map, in insertion order.
- `MediaKeyStatusMap.values()`
  - : Returns a new `Iterator` object containing values for each element in the status map, in insertion order.
- `MediaKeyStatusMap[Symbol.iterator]()`
  - : Returns a new `Iterator` object containing an array of `[key, value]` for each element in the status map, in insertion order.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MediaKeyStatusMap. Licence: CC BY-SA 2.5, code examples CC0.
