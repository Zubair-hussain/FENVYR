# FFI: ffi.dlsym(handle, symbol)

* `handle` {DynamicLibrary}
* `symbol` {string}
* Returns: {bigint}

Resolves a symbol address from a loaded library.

This is equivalent to calling `handle.getSymbol(symbol)`.

---
Source: Node.js documentation, https://nodejs.org/api/ffi.html. Licence: MIT.
