# WorkerGlobalScope: Instance properties

_This interface inherits properties from the `EventTarget` interface._

- `WorkerGlobalScope.caches` (read-only)
  - : Returns the `CacheStorage` object associated with the current context. This object enables functionality such as storing assets for offline use, and generating custom responses to requests.
- `WorkerGlobalScope.crossOriginIsolated` (read-only)
  - : Returns a boolean value that indicates whether the website is in a cross-origin isolation state.
- `WorkerGlobalScope.crypto` (read-only)
  - : Returns the `Crypto` object associated to the global object.
- `WorkerGlobalScope.fonts` (read-only)
  - : Returns the `FontFaceSet` associated with the worker.
- `WorkerGlobalScope.indexedDB` (read-only)
  - : Provides a mechanism for workers to asynchronously access capabilities of indexed databases; returns an `IDBFactory` object.
- `WorkerGlobalScope.isSecureContext` (read-only)
  - : Returns a boolean indicating whether the current context is secure (`true`) or not (`false`).
- `WorkerGlobalScope.location` (read-only)
  - : Returns the `WorkerLocation` associated with the worker. It is a specific location object, mostly a subset of the `Location` for browsing scopes, but adapted to workers.
- `WorkerGlobalScope.navigator` (read-only)
  - : Returns the `WorkerNavigator` associated with the worker. It is a specific navigator object, mostly a subset of the `Navigator` for browsing scopes, but adapted to workers.
- `WorkerGlobalScope.origin` (read-only)
  - : Returns the global object's origin, serialized as a string.
- `WorkerGlobalScope.performance` (read-only)
  - : Returns the `Performance` associated with the worker. Only a subset of the properties and methods of the `Performance` interface are available to workers.
- `WorkerGlobalScope.scheduler` (read-only)
  - : Returns the `Scheduler` object associated with the current context. This is the entry point for using the [Prioritized Task Scheduling API](https://developer.mozilla.org/en-US/docs/Web/API/Prioritized_Task_Scheduling_API).
- `WorkerGlobalScope.trustedTypes` (read-only)
  - : Returns the `TrustedTypePolicyFactory` object associated with the global object, providing the entry point for using the `Trusted Types API`.
- `WorkerGlobalScope.self` (read-only)
  - : Returns a reference to the `WorkerGlobalScope` itself. Most of the time it is a specific scope like `DedicatedWorkerGlobalScope`, `SharedWorkerGlobalScope` or `ServiceWorkerGlobalScope`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WorkerGlobalScope. Licence: CC BY-SA 2.5, code examples CC0.
