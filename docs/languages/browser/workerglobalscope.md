# WorkerGlobalScope

The **`WorkerGlobalScope`** interface of the [Web Workers API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API) is an interface representing the scope of any worker. Workers have no browsing context; this scope contains the information usually conveyed by `Window` objects — in this case event handlers, the console or the associated `WorkerNavigator` object. Each `WorkerGlobalScope` has its own event loop.

This interface is usually specialized by each worker type: `DedicatedWorkerGlobalScope` for dedicated workers, `SharedWorkerGlobalScope` for shared workers, and `ServiceWorkerGlobalScope` for [ServiceWorker](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API). The `self` property returns the specialized scope for each context.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WorkerGlobalScope. Licence: CC BY-SA 2.5, code examples CC0.
