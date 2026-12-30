# Performance measurement APIs: Class: RecordableHistogram extends Histogram

### `histogram.add(other)`

* `other` {RecordableHistogram}

Adds the values from `other` to this histogram.

### `histogram.record(val)`

* `val` {number|bigint} The amount to record in the histogram. Must be an
  integer greater than or equal to `0`.

Values smaller than the histogram's `lowest` option, including `0`, might not
be distinguishable from each other.

### `histogram.recordDelta()`

Calculates the amount of time (in nanoseconds) that has passed since the
previous call to `recordDelta()` and records that amount in the histogram.

### `histogram.recordCorrected(val, expectedInterval)`

* `val` {number|bigint} The value to record. Must be an integer greater than or
  equal to `0`.
* `expectedInterval` {number|bigint} The expected recording interval.

Records a value with coordinated omission correction. When a system stall
prevents timely recording, this method backfills intermediate values at
`expectedInterval` steps between the previously recorded value and `val`.
This compensates for measurement gaps that would otherwise underrepresent
latency.

### `histogram.subtract(other)`

* `other` {RecordableHistogram}

Subtracts the values of `other` from this histogram. Both histograms should
have compatible configurations. Bucket counts that would become negative
are clamped to zero. Increments `histogram.resetCount`.

---
Source: Node.js documentation, https://nodejs.org/api/perf_hooks.html. Licence: MIT.
