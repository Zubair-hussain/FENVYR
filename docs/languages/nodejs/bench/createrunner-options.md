# Benchmark runner: createRunner([options])

* `options` {Object}
  * `gc` {string} Overrides the [garbage collection][] mode for every
    benchmark declared through this runner. One of `'none'`, `'once'`, or
    `'sample'`.
  * `yieldBetweenSamples` {boolean} Schedule an event loop turn between sample
    callbacks. Disabling this also prevents timer-based abort signals from
    firing between synchronous callbacks. Benchmark timeouts continue to be
    checked against a monotonic deadline. **Default:** `true`.
* Returns: {Object} An isolated benchmark runner with bound `after`, `afterEach`,
  `before`, `beforeEach`, `bench`, `describe`, `run`, and `suite` functions.

Creates an explicitly started benchmark runner. Declarations made through one
runner do not interact with declarations made through another runner or through
the module-level functions. Call the returned `run()` function to start the
runner and obtain its {BenchmarksStream}.

Each runner can be started once. Its `run()` function accepts the same options
as the module-level [`run()`][]. `run({ gc })` and `run({ yieldBetweenSamples })`
override the values passed to `createRunner()`. Unlike the module-level runner, a failed
benchmark in an explicit runner does not change the process exit code.

---
Source: Node.js documentation, https://nodejs.org/api/bench.html. Licence: MIT.
