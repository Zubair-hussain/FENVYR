# Storage API: Interfaces

- `StorageManager`
  - : Provides an interface for managing persistence permissions and estimating available storage.

### Extensions to other interfaces

- `Navigator.storage` (read-only)
  - : Returns the singleton `StorageManager` object used for managing persistence permissions and estimating available storage on a site-by-site/app-by-app basis.
- `WorkerNavigator.storage` (read-only)
  - : Returns a `StorageManager` interface for managing persistence permissions and estimating available storage.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Storage_API. Licence: CC BY-SA 2.5, code examples CC0.
