# SharedWorkerGlobalScope

The **`SharedWorkerGlobalScope`** object (the `SharedWorker` global scope) is accessible through the `self` keyword. Some additional global functions, namespaces objects, and constructors, not typically associated with the worker global scope, but available on it, are listed in the [JavaScript Reference](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference). See the complete list of [functions available to workers](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Functions_and_classes_available_to_workers).

## Instance properties

_This interface inherits properties from the `WorkerGlobalScope` interface, and its parent `EventTarget`._

- `SharedWorkerGlobalScope.name` (read-only)
  - : The name that the `SharedWorker` was (optionally) given when it was created using the `SharedWorker()` constructor. This is mainly useful for debugging purposes.

## Instance methods

_This interface inherits methods from the `WorkerGlobalScope` interface, and its parent `EventTarget`._

- `SharedWorkerGlobalScope.close()`
  - : Discards any tasks queued in the `SharedWorkerGlobalScope`'s event loop, effectively closing this particular scope.

## Events

Listen to this event using `addEventListener()` or by assigning an event listener to the `oneventname` property of this interface.

- `connect`
  - : Fired on shared workers when a new client connects.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SharedWorkerGlobalScope. Licence: CC BY-SA 2.5, code examples CC0.
