# JavaScript technologies overview: Other notable APIs

- The `setTimeout()` and `setInterval()` functions were first specified on the `Window` interface in HTML Standard.
- [XMLHttpRequest](https://xhr.spec.whatwg.org/) makes it possible to send asynchronous HTTP requests.
- The [Fetch API](https://fetch.spec.whatwg.org/) provides a more ergonomic abstraction for network requests.
- The [CSS Object Model](https://drafts.csswg.org/cssom/) abstracts CSS rules as objects.
- [WebWorkers](https://html.spec.whatwg.org/multipage/workers.html) allow parallel computation.
- [WebSockets](https://html.spec.whatwg.org/multipage/#network) allow low-level bidirectional communication.
- [Canvas 2D Context](https://html.spec.whatwg.org/multipage//#2dcontext) is a drawing API for [`<canvas>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/canvas).
- The [WebAssembly interface](https://webassembly.github.io/spec/js-api/) provides utilities for communication between JavaScript code and [WebAssembly](https://developer.mozilla.org/en-US/docs/WebAssembly) modules.

Non-browser environments (like Node.js) often do not have DOM APIs — because they don't interact with a document — but they still usually implement many web APIs, such as `fetch()` and `setTimeout()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/JavaScript_technologies_overview. Licence: CC BY-SA 2.5, code examples CC0.
