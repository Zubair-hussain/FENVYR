# HTTPS: https.globalAgent

Global instance of [`https.Agent`][] for all HTTPS client requests. Diverges
from a default [`https.Agent`][] configuration by having `keepAlive` enabled and
a `timeout` of 5 seconds.

---
Source: Node.js documentation, https://nodejs.org/api/https.html. Licence: MIT.
