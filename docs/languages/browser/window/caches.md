# Window: caches property

The **`caches`** read-only property of the `Window` interface returns the `CacheStorage` object associated with the current context.
This object enables functionality such as storing assets for offline use, and generating custom responses to requests.

## Value

A `CacheStorage` object.

## Examples

The following example shows how a window can retrieve cached data.

```js
caches.open("v1").then((cache) => cache.match("/list"));
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/caches. Licence: CC BY-SA 2.5, code examples CC0.
