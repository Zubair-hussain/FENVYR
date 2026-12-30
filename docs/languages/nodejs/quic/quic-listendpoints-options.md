# QUIC: quic.listEndpoints([options])

* `options` {object}
  * `active` {boolean} If `true` (the default), only returns endpoints that are
    active (not destroyed, not closing, and not busy). If `false` returns all
    endpoints.
* Returns: {quic.QuicEndpoint\[]}

Returns the list of all `QuicEndpoint` instances. By default, only active
endpoints are returned.

---
Source: Node.js documentation, https://nodejs.org/api/quic.html. Licence: MIT.
