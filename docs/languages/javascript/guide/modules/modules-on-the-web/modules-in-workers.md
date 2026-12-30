# Using modules on the web: Modules in workers

Documents aren't the only place where modules run: [workers](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API) can be modules too. You need to opt into modules by passing `type: "module"` to the `Worker()` or `SharedWorker()` constructor, or to `navigator.serviceWorker.register()`:

```js
const worker = new Worker("./worker.js", { type: "module" });
```

The worker's file becomes the entry point of its own [module graph](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Module_graph).

You can only use `import` declarations or `import()` to import other modules inside a module worker. Calling `importScripts()` throws a `TypeError`. Note that dynamic `import()` is not available in service workers, so all of a module service worker's code must be reachable through static imports. [Worklets](https://developer.mozilla.org/en-US/docs/Web/API/Worklet) load their code with `addModule()`, which is always a module.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Modules/Modules_on_the_web. Licence: CC BY-SA 2.5, code examples CC0.
