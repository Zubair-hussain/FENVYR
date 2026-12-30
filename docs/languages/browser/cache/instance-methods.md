# Cache: Instance methods

- `Cache.match()`
  - : Returns a `Promise` that resolves to the response associated with the first matching request in the `Cache` object.
- `Cache.matchAll()`
  - : Returns a `Promise` that resolves to an array of all matching responses in the `Cache` object.
- `Cache.add()`
  - : Takes a URL, retrieves it and adds the resulting response object to the given cache. This is functionally equivalent to calling `fetch()`, then using `put()` to add the results to the cache.
- `Cache.addAll()`
  - : Takes an array of URLs, retrieves them, and adds the resulting response objects to the given cache.
- `Cache.put()`
  - : Takes both a request and its response and adds it to the given cache.
- `Cache.delete()`
  - : Finds the `Cache` entry whose key is the request, returning a `Promise` that resolves to `true` if a matching `Cache` entry is found and deleted. If no `Cache` entry is found, the promise resolves to `false`.
- `Cache.keys()`
  - : Returns a `Promise` that resolves to an array of `Cache` keys.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Cache. Licence: CC BY-SA 2.5, code examples CC0.
