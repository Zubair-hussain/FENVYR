# CacheStorage

The **`CacheStorage`** interface represents the storage for `Cache` objects.

The interface:

- Provides a master directory of all the named caches that can be accessed by a `ServiceWorker` or other type of worker or `window` scope (you're not limited to only using it with service workers).
- Maintains a mapping of string names to corresponding `Cache` objects.

Use `CacheStorage.open()` to obtain a `Cache` instance.

Use `CacheStorage.match()` to check if a given `Request` is a key in any of the `Cache` objects that the `CacheStorage` object tracks.

You can access `CacheStorage` through the `Window.caches` property in windows or through the `WorkerGlobalScope.caches` property in workers.

> [!NOTE]
> `CacheStorage` always rejects with a `SecurityError` on untrusted origins (i.e., those that aren't using HTTPS, although this definition will likely become more complex in the future.) When testing on Firefox, you can get around this by checking the **Enable Service Workers over HTTP (when toolbox is open)** option in the Firefox DevTools options/gear menu. Furthermore, because `CacheStorage` requires file-system access, it may be unavailable in private mode in Firefox.

> [!NOTE]
> `CacheStorage.match()` is a convenience method. Equivalent functionality to match a cache entry can be implemented by returning an array of cache names from `CacheStorage.keys()`, opening each cache with `CacheStorage.open()`, and matching the one you want with `Cache.match()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CacheStorage. Licence: CC BY-SA 2.5, code examples CC0.
