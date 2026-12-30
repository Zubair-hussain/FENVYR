# HTTP: http.globalAgent

* Type: {http.Agent}

Global instance of `Agent` which is used as the default for all HTTP client
requests. Diverges from a default `Agent` configuration by having `keepAlive`
enabled and a `timeout` of 5 seconds.

---
Source: Node.js documentation, https://nodejs.org/api/http.html. Licence: MIT.
