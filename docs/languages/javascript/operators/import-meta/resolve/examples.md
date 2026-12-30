# import.meta.resolve(): Examples

### Resolve a path for the Worker() constructor

`import.meta.resolve()` is particularly valuable for APIs that take a path to a script file as an argument, such as the [`Worker()`](https://developer.mozilla.org/en-US/docs/Web/API/Worker/Worker) constructor:

```js
// -- main.js --
const workerPath = import.meta.resolve("./worker.js");
const worker = new Worker(workerPath, { type: "module" });
worker.addEventListener("message", console.log);
```

```js
// -- worker.js --
self.postMessage("hello!");
```

This is also useful to calculate paths for other workers, such as [service workers](https://developer.mozilla.org/en-US/docs/Web/API/ServiceWorker) and [shared workers](https://developer.mozilla.org/en-US/docs/Web/API/SharedWorker). However, if you are using a relative path to calculate the URL of a service worker, keep in mind that the directory of the resolved path determines its [registration scope](https://developer.mozilla.org/en-US/docs/Web/API/ServiceWorkerRegistration/scope) by default (although a different scope can be specified [during registration](https://developer.mozilla.org/en-US/docs/Web/API/ServiceWorkerContainer/register)).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/import.meta/resolve. Licence: CC BY-SA 2.5, code examples CC0.
