# WorkerGlobalScope: Instance methods

_This interface inherits methods from the `EventTarget` interface._

- `WorkerGlobalScope.atob()`
  - : Decodes a string of data which has been encoded using base-64 encoding.
- `WorkerGlobalScope.btoa()`
  - : Creates a base-64 encoded ASCII string from a string of binary data.
- `WorkerGlobalScope.clearInterval()`
  - : Cancels the repeated execution set using `WorkerGlobalScope.setInterval()`.
- `WorkerGlobalScope.clearTimeout()`
  - : Cancels the delayed execution set using `WorkerGlobalScope.setTimeout()`.
- `WorkerGlobalScope.createImageBitmap()`
  - : Accepts a variety of different image sources, and returns a `Promise` which resolves to an `ImageBitmap`. Optionally the source is cropped to the rectangle of pixels originating at _(sx, sy)_ with width sw, and height sh.
- `WorkerGlobalScope.dump()` (deprecated) (not standard)
  - : Allows you to write a message to stdout — i.e., in your terminal. This is the same as Firefox's `window.dump`, but for workers.
- `WorkerGlobalScope.fetch()`
  - : Starts the process of fetching a resource from the network.
- `WorkerGlobalScope.importScripts()`
  - : Imports one or more scripts into the worker's scope. You can specify as many as you'd like, separated by commas. For example: `importScripts('foo.js', 'bar.js');`.
- `WorkerGlobalScope.queueMicrotask()`
  - : Queues a microtask to be executed at a safe time prior to control returning to the browser's event loop.
- `WorkerGlobalScope.setInterval()`
  - : Schedules a function to execute every time a given number of milliseconds elapses.
- `WorkerGlobalScope.setTimeout()`
  - : Schedules a function to execute in a given amount of time.
- `WorkerGlobalScope.structuredClone()`
  - : Creates a [deep clone](https://developer.mozilla.org/en-US/docs/Glossary/Deep_copy) of a given value using the [structured clone algorithm](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Structured_clone_algorithm).
- `WorkerGlobalScope.reportError()`
  - : Reports an error in a script, emulating an unhandled exception.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WorkerGlobalScope. Licence: CC BY-SA 2.5, code examples CC0.
