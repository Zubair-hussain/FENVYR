# FFI: ffi.exportArrayBuffer(arrayBuffer, pointer, length)

* `arrayBuffer` {ArrayBuffer}
* `pointer` {bigint}
* `length` {number}

Copies bytes from an `ArrayBuffer` into native memory.

`length` must be at least `arrayBuffer.byteLength`.

`pointer` must refer to writable native memory with at least `length` bytes of
available storage. This function does not allocate memory on its own.

---
Source: Node.js documentation, https://nodejs.org/api/ffi.html. Licence: MIT.
