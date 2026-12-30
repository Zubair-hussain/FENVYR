# Worker: terminate() method

The **`terminate()`** method of the `Worker` interface immediately terminates the `Worker`. This does not offer the worker an opportunity to finish its operations; it is stopped at once.

## Syntax

```js
terminate()
```

### Parameters

None.

### Return value

None (`undefined`).

## Examples

The following code snippet shows creation of a `Worker` object using the `Worker()` constructor, which is then immediately terminated.

```js
const myWorker = new Worker("worker.js");

myWorker.terminate();
```

> [!NOTE]
> DedicatedWorkers and SharedWorkers can also be stopped from the `Worker` instance using the `DedicatedWorkerGlobalScope.close()` or `SharedWorkerGlobalScope.close()` methods.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Worker/terminate. Licence: CC BY-SA 2.5, code examples CC0.
