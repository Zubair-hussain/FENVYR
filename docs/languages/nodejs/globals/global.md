# Global objects: global

> Stability: 3 - Legacy. Use [`globalThis`][] instead.

* Type: {Object} The global namespace object.

In browsers, the top-level scope has traditionally been the global scope. This
means that `var something` will define a new global variable, except within
ECMAScript modules. In Node.js, this is different. The top-level scope is not
the global scope; `var something` inside a Node.js module will be local to that
module, regardless of whether it is a [CommonJS module][] or an
[ECMAScript module][].

---
Source: Node.js documentation, https://nodejs.org/api/globals.html. Licence: MIT.
