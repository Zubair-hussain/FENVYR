# Using Web Workers: Functions and interfaces available in workers

You can use most standard JavaScript features inside a web worker, including:

- `Navigator`
- `fetch()`
- `Array`, `Date`, `Math`, and `String`
- `setTimeout()` and `setInterval()`

The main thing you _can't_ do in a Worker is directly affect the parent page. This includes manipulating the DOM and using that page's objects. You have to do it indirectly, by sending a message back to the main script via `DedicatedWorkerGlobalScope.postMessage()`, then doing the changes in event handler.

> [!NOTE]
> You can test whether a method or interface is available to workers using the [Worker Playground](https://mdn.github.io/dom-examples/web-workers/worker-playground/).

> [!NOTE]
> For a complete list of functions available to workers, see [Functions and interfaces available to workers](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Functions_and_classes_available_to_workers).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Web_Workers_API/Using_web_workers. Licence: CC BY-SA 2.5, code examples CC0.
