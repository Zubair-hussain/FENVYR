# VM (executing JavaScript): vm.isContext(object)

* `object` {Object}
* Returns: {boolean}

Returns `true` if the given `object` object has been [contextified][] using
[`vm.createContext()`][], or if it's the global object of a context created
using [`vm.constants.DONT_CONTEXTIFY`][].

---
Source: Node.js documentation, https://nodejs.org/api/vm.html. Licence: MIT.
