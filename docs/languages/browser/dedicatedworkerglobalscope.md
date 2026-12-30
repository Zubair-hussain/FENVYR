# DedicatedWorkerGlobalScope

The **`DedicatedWorkerGlobalScope`** object (the `Worker` global scope) is accessible through the `self` keyword. Some additional global functions, namespaces objects, and constructors, not typically associated with the worker global scope, but available on it, are listed in the [JavaScript Reference](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference). See also: [Functions available to workers](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Functions_and_classes_available_to_workers).

## Instance properties

_This interface inherits properties from the `WorkerGlobalScope` interface, and its parent `EventTarget`._

- `DedicatedWorkerGlobalScope.name` (read-only)
  - : The name that the `Worker` was (optionally) given when it was created using the `Worker()` constructor. This is mainly useful for debugging purposes.

## Instance methods

_This interface inherits methods from the `WorkerGlobalScope` interface, and its parent `EventTarget`._

- `DedicatedWorkerGlobalScope.close()`
  - : Discards any tasks queued in the `WorkerGlobalScope`'s event loop, effectively closing this particular scope.
- `DedicatedWorkerGlobalScope.postMessage()`
  - : Sends a message — which can consist of `any` JavaScript object — to the parent document that first spawned the worker.
- `DedicatedWorkerGlobalScope.cancelAnimationFrame()`
  - : Cancels an animation frame request previously scheduled through a call to `requestAnimationFrame()`.
- `DedicatedWorkerGlobalScope.requestAnimationFrame()`
  - : Perform an animation frame request and call a user-supplied callback function before the next repaint.

## Events

Listen to this event using `addEventListener()` or by assigning an event listener to the `oneventname` property of this interface.

- `message`
  - : Fired when the worker receives a message from its parent.
- `messageerror`
  - : Fired when a worker receives a message that can't be deserialized.
- `rtctransform`
  - : Fired when an encoded video or audio frame has been queued for processing by a `WebRTC Encoded Transform`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DedicatedWorkerGlobalScope. Licence: CC BY-SA 2.5, code examples CC0.
