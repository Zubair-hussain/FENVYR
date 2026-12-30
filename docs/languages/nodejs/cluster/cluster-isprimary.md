# Cluster: cluster.isPrimary

* Type: {boolean}

True if the process is a primary. This is determined
by the `process.env.NODE_UNIQUE_ID`. If `process.env.NODE_UNIQUE_ID` is
undefined, then `isPrimary` is `true`.

---
Source: Node.js documentation, https://nodejs.org/api/cluster.html. Licence: MIT.
