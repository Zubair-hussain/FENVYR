# SyncEvent

The **`SyncEvent`** interface of the `Background Synchronization API` represents a sync action that is dispatched on the `ServiceWorkerGlobalScope` of a ServiceWorker.

This interface inherits from the `ExtendableEvent` interface.

## Constructor

- `SyncEvent()`
  - : Creates a new `SyncEvent` object.

## Instance properties

_Inherits properties from its parent, `ExtendableEvent` and `Event`_.

- `SyncEvent.tag` (read-only)
  - : Returns the developer-defined identifier for this `SyncEvent`.
- `SyncEvent.lastChance` (read-only)
  - : Returns `true` if the user agent will not make further synchronization attempts after the current attempt.

## Instance methods

_Inherits methods from its parent, `ExtendableEvent` and `Event`_.

None.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SyncEvent. Licence: CC BY-SA 2.5, code examples CC0.
