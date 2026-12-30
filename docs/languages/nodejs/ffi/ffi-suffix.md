# FFI: ffi.suffix

* {string}

The native shared library suffix for the current platform:

* `'dylib'` on macOS
* `'so'` on Unix-like platforms
* `'dll'` on Windows

This can be used to build portable library paths:

```cjs
const { suffix } = require('node:ffi');

const path = `libsqlite3.${suffix}`;
```

---
Source: Node.js documentation, https://nodejs.org/api/ffi.html. Licence: MIT.
