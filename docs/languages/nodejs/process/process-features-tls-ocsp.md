# Process: process.features.tls_ocsp

> Stability: 0 - Deprecated. Use `process.features.tls` instead.

* Type: {boolean}

A boolean value that is `true` if the current Node.js build includes support for OCSP in TLS.

In Node.js 11.0.0 and later versions, the OpenSSL dependencies feature unconditional OCSP support.
This value is therefore identical to that of `process.features.tls`.

---
Source: Node.js documentation, https://nodejs.org/api/process.html. Licence: MIT.
