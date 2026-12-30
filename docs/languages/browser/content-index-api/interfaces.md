# Content Index API: Interfaces

- `ContentIndex` (experimental)
  - : Provides functionality to register content available offline.
- `ContentIndexEvent` (experimental)
  - : Defines the object used to represent the `contentdelete` event.

### Extensions to other interfaces

The following additions to the `ServiceWorker` have been specified in the Content Index API spec to provide an entry point for using content indexing.

- `ServiceWorkerRegistration.index` (read-only) (experimental)
  - : Returns a reference to the `ContentIndex` interface for indexing cached pages.
- `contentdelete` event (experimental)
  - : Fired when content is removed by the user agent.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Content_Index_API. Licence: CC BY-SA 2.5, code examples CC0.
