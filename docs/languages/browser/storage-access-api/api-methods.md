# Storage Access API: API methods

- `Document.hasStorageAccess()`
  - : Returns a `Promise` that resolves with a boolean value indicating whether the document has access to third-party cookies.
- `Document.hasUnpartitionedCookieAccess()`
  - : New name for `Document.hasStorageAccess()`.
- `Document.requestStorageAccess()`
  - : Allows content loaded in a third-party context (i.e., embedded in an `<iframe>`) to request access to third-party cookies and unpartitioned state; returns a `Promise` that resolves if the access was granted, and rejects if access was denied.
- `Document.requestStorageAccessFor()` (deprecated)
  - : A non-standard deprecated extension to the Storage Access API that allows top-level sites to request third-party cookie access on behalf of embedded content originating from another site in the same [related website set](https://privacysandbox.google.com/cookies/related-website-sets-integration). Returns a `Promise` that resolves if the access was granted, and rejects if access was denied.

> [!NOTE]
> User interaction propagates to the promise returned by these methods, allowing the callers to take actions requiring user interaction without requiring a second click. For example, a caller could open a pop-up window from the resolved promise without triggering Firefox's pop-up blocker.

### Additions to other APIs

- `Permissions.query()`, the `"storage-access"` feature name
  - : In supporting browsers, this can query whether third-party cookie access has been granted in general, that is, to another same-site embed. If so, you can call `requestStorageAccess()` without user interaction, and the promise will resolve automatically.
- `Permissions.query()`, the `"top-level-storage-access"` feature name (experimental)
  - : A separate feature name used to query whether permission to access third-party cookies has already been granted via `requestStorageAccessFor()`. If so, you don't need to call `requestStorageAccessFor()` again.

### Additions to HTTP

#### Permissions-Policy

- `Permissions-Policy: storage-access`
  - : The `storage-access` `Permissions-Policy` directive controls whether a document loaded in a third-party context (i.e., embedded in an `<iframe>`) is allowed to use the storage access API to request access to unpartitioned cookies.

#### Storage access headers

- `Sec-Fetch-Storage-Access`
  - : Indicates the "storage access status" for the current request context, which will be one of `none`, `inactive`, or `active`.
- `Activate-Storage-Access`
  - : Used in response to `Sec-Fetch-Storage-Access` to indicate that the browser can activate an existing permission for secure access and retry the request with cookies, or load a resource with cookie access if it already has an activated permission.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Storage_Access_API. Licence: CC BY-SA 2.5, code examples CC0.
