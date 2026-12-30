# Global objects: localStorage

> Stability: 1.2 - Release candidate. Disable this API with [`--no-experimental-webstorage`][].

A browser-compatible implementation of [`localStorage`][]. Data is stored
unencrypted in the file specified by the [`--localstorage-file`][] CLI flag.
The maximum amount of data that can be stored is 10 MB.
Any modification of this data outside of the Web Storage API is not supported.
`localStorage` data is not stored per user or per request when used in the context
of a server, it is shared across all users and requests.

---
Source: Node.js documentation, https://nodejs.org/api/globals.html. Licence: MIT.
