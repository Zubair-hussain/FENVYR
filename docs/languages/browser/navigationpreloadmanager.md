# NavigationPreloadManager

The **`NavigationPreloadManager`** interface of the [Service Worker API](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API) provides methods for managing the preloading of resources in parallel with service worker bootup.

If supported, an object of this type is returned by `ServiceWorkerRegistration.navigationPreload`.
The result of a preload fetch request is waited on using the promise returned by `FetchEvent.preloadResponse`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/NavigationPreloadManager. Licence: CC BY-SA 2.5, code examples CC0.
