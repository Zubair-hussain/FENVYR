# FFI: Signature objects

Functions and callbacks are described with signature objects.

Signature objects may contain the following properties, both of which are
optional:

* `return` {string} A [type name][type names] specifying the return type of the
  function or callback. **Default:** `'void'`.
* `arguments` {string\[]} An array of [type names][] specifying the argument
  type list of the function or callback. **Default:** `[]`.

```js
const signature = {
  return: 'int32',
  arguments: ['int32', 'int32'],
};
```

---
Source: Node.js documentation, https://nodejs.org/api/ffi.html. Licence: MIT.
