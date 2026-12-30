# Domain

> Stability: 0 - Deprecated

**This module is deprecated and should not be used.** Loading the module emits
a runtime deprecation warning (`DEP0032`). Most developers should **not** have
cause to use this module. Users who absolutely must have the functionality
that domains provide may rely on it for the time being but should expect to
have to migrate to a different solution in the future.

Domains provide a way to handle multiple different IO operations as a
single group. If any of the event emitters or callbacks registered to a
domain emit an `'error'` event, or throw an error, then the domain object
will be notified, rather than losing the context of the error in the
`process.on('uncaughtException')` handler, or causing the program to
exit immediately with an error code.

---
Source: Node.js documentation, https://nodejs.org/api/domain.html. Licence: MIT.
