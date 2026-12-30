# TLS (SSL): tls.connect(path[, options][, callback])

* `path` {string} Default value for `options.path`.
* `options` {Object} See [`tls.connect()`][].
* `callback` {Function} See [`tls.connect()`][].
* Returns: {tls.TLSSocket}

Same as [`tls.connect()`][] except that `path` can be provided
as an argument instead of an option.

A path option, if specified, will take precedence over the path argument.

---
Source: Node.js documentation, https://nodejs.org/api/tls.html. Licence: MIT.
