# Functions and classes available to Web Workers

In addition to the standard [JavaScript](https://developer.mozilla.org/en-US/docs/Web/JavaScript) set of functions (such as `String`, `Array`, `Object`, `JSON`, etc.), there are a variety of functions (and APIs) available in the workers. This article provides a list of those.

## Functions available in workers

The following functions are available to workers:

- `WorkerGlobalScope.atob()`
- `WorkerGlobalScope.btoa()`
- `WorkerGlobalScope.clearInterval()`
- `WorkerGlobalScope.clearTimeout()`
- `WorkerGlobalScope.createImageBitmap()`
- `WorkerGlobalScope.dump()` (not standard)
- `WorkerGlobalScope.fetch()`
- `WorkerGlobalScope.queueMicrotask()`
- `WorkerGlobalScope.reportError()`
- `WorkerGlobalScope.setInterval()`
- `WorkerGlobalScope.setTimeout()`
- `WorkerGlobalScope.structuredClone()`
- `DedicatedWorkerGlobalScope.postMessage()` (dedicated workers only)
- `DedicatedWorkerGlobalScope.requestAnimationFrame()` (dedicated workers only)
- `DedicatedWorkerGlobalScope.cancelAnimationFrame()` (dedicated workers only)

The following functions are **only** available to workers:

- `WorkerGlobalScope.importScripts()`

## Web APIs available in workers

> [!NOTE]
> If a listed API is supported by a platform in a particular version, then it can generally be assumed to be available in web workers. You can test support for a particular object or function using the [Worker Playground](https://mdn.github.io/dom-examples/web-workers/worker-playground/).

The following Web APIs are available to workers:

- `Background Fetch API`
- `Background Synchronization API`
- `Barcode Detection API`
- `Broadcast Channel API`
- `Canvas API`
- `Channel Messaging API`
- `Compression Streams API`
- `Compute Pressure API`
- `Console API`
- `Content Index API`
- `Cookie Store API` (service workers only)
- `CSS Font Loading API`
- `CSS Typed Object Model API` (excluding `StylePropertyMap`)
- `Encoding API`
- `Fetch API`
- `File API`
- `File System API`
- `Idle Detection API`
- `IndexedDB API`
- `Media Capabilities API`
- `Media Source Extensions API` (dedicated workers only)
- `Network Information API`
- `Notifications API`
- `Payment Handler API`
- `Performance API`
- `Permissions API`
- `Prioritized Task Scheduling API`
- `Push API`
- `Reporting API`
- `Server-Sent Events`
- `Service Worker API`
- `Streams API`
- `Trusted Types API`
- `URL API`
- `URL Pattern API`
- `User-Agent Client Hints API`
- `Web Crypto API`
- `Web Locks API`
- `Web Serial API`
- `Web Periodic Background Synchronization API`
- `WebCodecs API`
- `WebGL API`
- `WebGPU API`
- `WebHID API` (dedicated and service workers only)
- `WebUSB API`
- `WebSockets API`
- `XMLHttpRequest API`

Workers can also spawn other workers, so these APIs are also available:

- `Worker`
- `WorkerGlobalScope`
- `WorkerLocation`
- `WorkerNavigator`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Web_Workers_API/Functions_and_classes_available_to_workers. Licence: CC BY-SA 2.5, code examples CC0.
