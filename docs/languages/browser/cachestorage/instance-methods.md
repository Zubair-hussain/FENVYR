# CacheStorage: Instance methods

- `CacheStorage.match()`
  - : Checks if a given `Request` is a key in any of the `Cache` objects that the `CacheStorage` object tracks, and returns a `Promise` that resolves to that match.
- `CacheStorage.has()`
  - : Returns a `Promise` that resolves to `true` if a `Cache` object matching the `cacheName` exists.
- `CacheStorage.open()`
  - : Returns a `Promise` that resolves to the `Cache` object matching the `cacheName` (a new cache is created if it doesn't already exist.)
- `CacheStorage.delete()`
  - : Finds the `Cache` object matching the `cacheName`, and if found, deletes the `Cache` object and returns a `Promise` that resolves to `true`. If no `Cache` object is found, it resolves to `false`.
- `CacheStorage.keys()`
  - : Returns a `Promise` that will resolve with an array containing strings corresponding to all of the named `Cache` objects tracked by the `CacheStorage`. Use this method to iterate over a list of all the `Cache` objects.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CacheStorage. Licence: CC BY-SA 2.5, code examples CC0.
