# TLS (SSL): tls.getGroups()

* Returns: {string\[]}

Returns an array with the names of the TLS groups that can be used in the
`ecdhCurve` option of [`tls.createSecureContext()`][] and in
[`tls.DEFAULT_ECDH_CURVE`][]. Not all supported groups are enabled by default.

Requires OpenSSL 3.5 or later. Throws `ERR_CRYPTO_UNSUPPORTED_OPERATION`
otherwise.

```js
console.log(tls.getGroups()); // ['MLKEM1024', 'MLKEM512', 'MLKEM768', ...]
```

---
Source: Node.js documentation, https://nodejs.org/api/tls.html. Licence: MIT.
