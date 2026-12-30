# Benchmark runner: afterEach(fn)

* `fn` {Function|AsyncFunction} The hook function. It receives an object with
  the benchmark's `name`, `params`, and `signal`.

Registers a hook that runs once after each complete logical benchmark in the
current suite. It does not run after every sample. Per-sample cleanup belongs
in the benchmark function after `context.end()` or `context.record()`.

---
Source: Node.js documentation, https://nodejs.org/api/bench.html. Licence: MIT.
