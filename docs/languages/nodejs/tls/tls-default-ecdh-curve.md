# TLS (SSL): tls.DEFAULT_ECDH_CURVE

The default named curve or TLS group list to use for key agreement in TLS
clients and servers. The default value is `'auto'`, or the value of the
[`--tls-groups`][] command-line option. `'auto'` uses the OpenSSL default list.
With the bundled OpenSSL, that list prefers the `X25519MLKEM768` hybrid
post-quantum group for TLSv1.3. See [`tls.createSecureContext()`][] for further
information.

---
Source: Node.js documentation, https://nodejs.org/api/tls.html. Licence: MIT.
