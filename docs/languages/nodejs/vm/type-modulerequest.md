# VM (executing JavaScript): Type: ModuleRequest

* Type: {Object}
  * `specifier` {string} The specifier of the requested module.
  * `attributes` {Object} The `"with"` value passed to the
    [WithClause][] in a [ImportDeclaration][], or an empty object if no value was
    provided.
  * `phase` {string} The phase of the requested module (`"source"` or `"evaluation"`).

A `ModuleRequest` represents the request to import a module with given import attributes and phase.

---
Source: Node.js documentation, https://nodejs.org/api/vm.html. Licence: MIT.
