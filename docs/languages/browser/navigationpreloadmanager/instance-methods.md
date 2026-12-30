# NavigationPreloadManager: Instance methods

- `NavigationPreloadManager.enable()`
  - : Enables navigation preloading, returning a `Promise` that resolves with `undefined`.
- `NavigationPreloadManager.disable()`
  - : Disables navigation preloading, returning a `Promise` that resolves with `undefined`.
- `NavigationPreloadManager.setHeaderValue()`
  - : Sets the value of the `Service-Worker-Navigation-Preload` HTTP header sent in preloading requests and returns an empty `Promise`.
- `NavigationPreloadManager.getState()`
  - : Returns a `Promise` that resolves to an object with properties that indicate whether preloading is enabled, and what value will be sent in the `Service-Worker-Navigation-Preload` HTTP header in preloading requests.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/NavigationPreloadManager. Licence: CC BY-SA 2.5, code examples CC0.
