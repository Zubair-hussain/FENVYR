# TLS (SSL): tls.getCertificateCompressionAlgorithms()

* Returns: {string\[]}

Returns an array with the names of the RFC 8879 certificate compression
algorithms supported by the current OpenSSL build, suitable for use in the
`certificateCompression` option of [`tls.createSecureContext()`][]. Possible
values include `'zlib'`, `'brotli'`, and `'zstd'`.

The array is empty when certificate compression is unavailable.

```js
console.log(tls.getCertificateCompressionAlgorithms()); // ['zlib', 'brotli', 'zstd']
```

---
Source: Node.js documentation, https://nodejs.org/api/tls.html. Licence: MIT.
