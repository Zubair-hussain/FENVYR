# Cluster: Event: 'setup'

* `settings` {Object}

Emitted every time [`.setupPrimary()`][] is called.

The `settings` object is the `cluster.settings` object at the time
[`.setupPrimary()`][] was called and is advisory only, since multiple calls to
[`.setupPrimary()`][] can be made in a single tick.

If accuracy is important, use `cluster.settings`.

---
Source: Node.js documentation, https://nodejs.org/api/cluster.html. Licence: MIT.
