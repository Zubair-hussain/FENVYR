# Benchmark runner: Benchmark result

A completed benchmark result contains:

* `runId` {string} The opaque logical run identity.
* `fileRunId` {string} The opaque file runner or child execution identity.
* `entryFile` {string|null} The top-level file that caused this declaration.
* `benchId` {string} The stable declaration identity within the same source
  layout.
* `parentId` {string|null} The stable containing suite identity.
* `name` {string} The benchmark name.
* `namePath` {string\[]} The hierarchical suite and benchmark names.
* `file` {string} The declaration source file.
* `line` {number} The source line.
* `column` {number} The source column.
* `tags` {string\[]} The inherited canonical tags.
* `params` {Object} The canonical parameter metadata.
* `samples` {Object\[]} The exact measured samples in measurement invocation
  order.
* `summary` {Object}
  * `mean` {number} The equally weighted arithmetic mean of per-sample rates,
    not pooled throughput across all operations and durations.
  * `median` {number} The median per-sample rate.
  * `min` {number} The minimum per-sample rate.
  * `max` {number} The maximum per-sample rate.
  * `stddev` {number} The population standard deviation of rates.
  * `coefficientOfVariation` {number} `stddev / mean`.
  * `confidenceInterval` {Object} The 95% Student's t confidence interval for
    the mean rate, with `lower` and `upper` properties.
  * `medianConfidenceInterval` {Object} The 95% nonparametric confidence
    interval for the median rate, with `lower` and `upper` properties.
  * `skewness` {number} The skewness of the scaled rate histogram.

[`--bench-gc`]: cli.md#--bench-gcmode
[`context.record()`]: #contextrecordsample
[`createRunner()`]: #createrunneroptions
[`doNotOptimize()`]: #donotoptimizevalue
[`os`]: os.md
[`run()`]: #runoptions
[benchmark reporters]: #benchmark-reporters
[benchmark result]: #benchmark-result
[command-line options documentation]: cli.md#--bench
[garbage collection]: #garbage-collection

---
Source: Node.js documentation, https://nodejs.org/api/bench.html. Licence: MIT.
