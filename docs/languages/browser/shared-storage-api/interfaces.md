# Shared Storage API: Interfaces

- `SharedStorage`
  - : Represents the shared storage for a particular origin. It defines methods to write data to the shared storage.
- `WindowSharedStorage`
  - : Represents the shared storage for a particular origin as exposed to a standard browsing context. Among other things, it defines methods to use the available output gates, which act as proxies for the operations defined in the worklet.
- `WorkletSharedStorage`
  - : Represents the shared storage for a particular origin within a worklet context. Among other things, it defines methods to read the shared storage data.
- `SharedStorageWorklet`
  - : Represents the current origin's shared storage worklet. It contains the `addModule()` method for adding modules. Unlike a regular `Worklet`, the `SharedStorageWorklet` can have only a single module added to it, for privacy reasons.
- `SharedStorageWorkletGlobalScope`
  - : Represents the global scope of a `SharedStorageWorklet` module. It contains the functionality to `register` a defined operation and `access the shared storage`.

### Output gate operation signature definitions

- `SharedStorageOperation`
  - : Represents the base class for all different output gate operation types.
- `SharedStorageRunOperation`
  - : Represents a Run output gate operation.
- `SharedStorageSelectURLOperation`
  - : Represents a URL Selection output gate operation.

### Extensions to other interfaces

- `Window.sharedStorage`
  - : Returns the `WindowSharedStorage` object for the current origin.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Shared_Storage_API. Licence: CC BY-SA 2.5, code examples CC0.
