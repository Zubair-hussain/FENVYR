# Modules: `node:module` API: module.registerHooks(options)

> Stability: 1.2 - Release candidate

* `options` {Object}
  * `load` {Function|undefined} See [load hook][]. **Default:** `undefined`.
  * `resolve` {Function|undefined} See [resolve hook][]. **Default:** `undefined`.
* Returns: {Object} An object with the following property:
  * `deregister()` {Function} Remove the registered hooks so that they are no
    longer called. Hooks are otherwise retained for the lifetime of the running
    process.
  * `[Symbol.dispose]` {Function} The same as `deregister`.

Register [hooks][] that customize Node.js module resolution and loading behavior.
See [Customization hooks][]. The returned object can be used to
[deregister the hooks][deregistration of customization hooks].

---
Source: Node.js documentation, https://nodejs.org/api/module.html. Licence: MIT.
