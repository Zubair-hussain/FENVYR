# Web Storage API: Web Storage interfaces

- `Storage`
  - : Allows you to set, retrieve and remove data for a specific domain and storage type (session or local).
- `Window`
  - : The Web Storage API extends the `Window` object with two new properties — `Window.sessionStorage` and `Window.localStorage` — which provide access to the current domain's session and local `Storage` objects respectively, and a `storage` event handler that fires when a storage area changes (e.g., a new item is stored).
- `StorageEvent`
  - : The `storage` event is fired on a document's `Window` object when a storage area changes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Web_Storage_API. Licence: CC BY-SA 2.5, code examples CC0.
