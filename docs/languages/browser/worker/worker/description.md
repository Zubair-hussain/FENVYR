# Worker: Worker() constructor: Description

The **`Worker()`** constructor creates a `Worker` object that executes the classic script or module at the specified URL.

The script must be [same-origin](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy) with the associated document, but may itself import scripts or modules that are cross-origin (if permitted by CORS and other restrictions).
If a cross-origin worker is required, users must load it from an intermediate same-origin worker or a blob.

### Module and classic workers

A classic worker is one that is constructed from a classic script, while a module worker is constructed from an [ECMAScript module](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules).
The type of worker affects the worker constructor options, how the worker script is fetched, and how it is executed.

The code below shows two ways you can construct a classic worker, and also how you specify the `type` of `"module"` to create a module worker.
In both cases the script must be same-origin with the loading document and is resolved relative to the location of the launching document.

```js
// Construct a classic worker
const worker1 = new Worker("worker_classic.js");
const worker2 = new Worker("worker_classic.js", {
  type: "classic",
});

// Construct a module worker
const worker3 = new Worker("worker_module.js", {
  type: "module",
});
```

Module workers and their dependencies are loaded and executed using ECMAScript module semantics:

- Dependencies are imported via static [`import` statements](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import)
- Fetched asynchronously using [CORS](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS).
- All modules are resolved before any code is executed
- Must be served with the media type `Content-Type: text/javascript`
- Executed in Strict mode

Classic workers are fetched and executed as scripts:

- Dependencies are imported using the `WorkerGlobalScope.importScripts()` method
- Fetched synchronously in `no-cors` mode

### Importing scripts or modules

Module workers can import [ECMAScript modules](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules) using [`import` statements](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import).
Modules are fetched using CORS, so cross-origin modules must be served with the `Access-Control-Allow-Origin` header in order to be loaded.
Developers can specify whether or not credentials should be sent in cross-origin imports.

Classic workers can import scripts (but not modules) using the `WorkerGlobalScope.importScripts()` method.
Unlike modules, scripts are fetched in `no-cors` mode, and can be requested cross-origin even if the server does not set the appropriate CORS headers.
Credentials are sent for same-origin imports, but are usually not sent for cross-origin requests.

In addition, if the document has a [Content Security Policy (CSP)](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP), it must allow the origins of imported scripts or modules.
For modules the allowed sources are specified in `worker-src` (with fallback to `script-src` and `default-src` directives), while for classic scripts the sources are specified in `script-src` (with fallback to the `default-src` directives).

### `data:` and `blob:` URLs

`data:` URLs can be passed to the `url` parameter, but have an [opaque_origin](https://developer.mozilla.org/en-US/docs/Glossary/Origin#opaque_origin), which makes them cross-origin to all other origins including their owner.

Consequently, while the worker can still communicate with its owner using `postMessage()`, it's access to other external resources is highly restricted.
For example, a worker `fetch()` request would be cross-origin to its own site, and any requests to any origin must be granted by CORS.

`blob:` URLs should be used instead, where possible, because the URL inherits the origin of the document that created it.
This ensures that a worker created with a `blob:` URL is same-origin with the page that created it.
Note that if you're using a [Content Security Policy (CSP)](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP) to restrict what resources can be loaded into your worker, you will need to allow the `blob:` origin.

### Bundler considerations

Bundlers such as [webpack](https://webpack.js.org/guides/web-workers/), [Vite](https://vite.dev/guide/features.html#web-workers), and [Parcel](https://parceljs.org/languages/javascript/#web-workers), recommend passing URLs that are relative to [`import.meta.url`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/import.meta#url) to the `Worker()` constructor.

For example:

```js
const myWorker = new Worker(new URL("worker.js", import.meta.url));
```

This makes the path relative to the current script instead of the current HTML page, which allows the bundler to safely do optimizations like renaming (because otherwise the `worker.js` URL may point to a file not controlled by the bundler, so it cannot make any assumptions).

### Security considerations

The script or module specified by the `url` argument is executed in the web worker context, and may itself import other same-origin and cross-origin scripts.
If the `url` is provided by a user, this is a possible vector for [cross-site scripting (XSS)](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS) attacks.

While web workers do not have direct access to the owning document or window, it is still extremely risky to accept and execute arbitrary URLs from untrusted origins.
For module workers, but not classic workers, CORS will control what cross-origin resources can be requested.

A website should also control what scripts that are allowed to run using a [Content Security Policy (CSP)](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP) with the [`worker-src`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/worker-src) directive (or a fallback to [`child-src`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/child-src), [`script-src`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/script-src), or [`default-src`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/default-src)).
This can restrict scripts to those from the current origin, or a specific set of origins, or even particular files.

If you're using this property and [enforcing trusted types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) (using the [`require-trusted-types-for`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/require-trusted-types-for) CSP directive), you will need to always assign `TrustedScriptURL` objects instead of strings.
This ensures that the input is passed through a transformation function, which has the chance to reject or modify URLs needed by the worker before they are fetched.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Worker/Worker. Licence: CC BY-SA 2.5, code examples CC0.
