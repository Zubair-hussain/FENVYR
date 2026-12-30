# V8: v8.stopCoverage()

The `v8.stopCoverage()` method allows the user to stop the coverage collection
started by [`NODE_V8_COVERAGE`][], so that V8 can release the execution count
records and optimize code. This can be used in conjunction with
[`v8.takeCoverage()`][] if the user wants to collect the coverage on demand.

---
Source: Node.js documentation, https://nodejs.org/api/v8.html. Licence: MIT.
