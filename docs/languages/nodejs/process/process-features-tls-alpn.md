# Process: process.features.tls_alpn

> Stability: 0 - Deprecated. Use `process.features.tls` instead.

* Type: {boolean}

A boolean value that is `true` if the current Node.js build includes support for ALPN in TLS.

In Node.js 11.0.0 and later versions, the OpenSSL dependencies feature unconditional ALPN support.
This value is therefore identical to that of `process.features.tls`.

---
Source: Node.js documentation, https://nodejs.org/api/process.html. Licence: MIT.
