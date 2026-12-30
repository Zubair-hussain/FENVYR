# Web Crypto API

> Stability: 2 - Stable

Node.js provides an implementation of the [Web Crypto API][] standard.

Use `globalThis.crypto` or `require('node:crypto').webcrypto` to access this
module.

```mjs
const { subtle } = globalThis.crypto;
const key = await subtle.generateKey(
  { name: 'AES-GCM', length: 256 },
  false,
  ['encrypt', 'decrypt'],
);

console.log(key.type);
// secret
```

---
Source: Node.js documentation, https://nodejs.org/api/webcrypto.html. Licence: MIT.
