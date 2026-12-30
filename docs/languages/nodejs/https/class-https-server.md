# HTTPS: Class: https.Server

* Extends: {tls.Server}

See [`http.Server`][] for more information.

### `server.close([options][, callback])`

* `options` {Object}
  * `timeout` {integer} The number of milliseconds to wait for the remaining
    connections to end before destroying them. Must be greater than `0`.
    **Default:** no timeout.
* `callback` {Function}
* Returns: {https.Server}

See [`server.close()`][] in the `node:http` module.

### `server[Symbol.asyncDispose]()`

Calls [`server.close()`][httpsServerClose] and returns a promise that
fulfills when the server has closed.

### `server.closeAllConnections()`

See [`server.closeAllConnections()`][] in the `node:http` module.

### `server.closeIdleConnections()`

See [`server.closeIdleConnections()`][] in the `node:http` module.

### `server.headersTimeout`

* Type: {number} **Default:** `60000`

See [`server.headersTimeout`][] in the `node:http` module.

### `server.listen()`

Starts the HTTPS server listening for encrypted connections.
This method is identical to [`server.listen()`][] from [`net.Server`][].

### `server.maxHeadersCount`

* Type: {number} **Default:** `1000`

See [`server.maxHeadersCount`][] in the `node:http` module.

### `server.requestTimeout`

* Type: {number} **Default:** `300000`

See [`server.requestTimeout`][] in the `node:http` module.

### `server.setTimeout([msecs][, callback])`

* `msecs` {number} **Default:** `120000` (2 minutes)
* `callback` {Function}
* Returns: {https.Server}

See [`server.setTimeout()`][] in the `node:http` module.

### `server.timeout`

* Type: {number} **Default:** 0 (no timeout)

See [`server.timeout`][] in the `node:http` module.

### `server.keepAliveTimeout`

* Type: {number} **Default:** `5000` (5 seconds)

See [`server.keepAliveTimeout`][] in the `node:http` module.

---
Source: Node.js documentation, https://nodejs.org/api/https.html. Licence: MIT.
