# Benchmark runner: Measurement model

Each warmup and measured sample invokes the benchmark function once with a
fresh {BenchContext}. The function must either call `context.start()` and
`context.end([operations])` exactly once, or call `context.record(sample)` exactly
once to provide an externally measured sample. Setup before `start()` and
cleanup after `end()` are outside the measured region. Promise-returning
functions are awaited.

By default, ten unreported warmup invocations run before the measured samples
so that early samples are less likely to be taken before the measured code has
been optimized. A fixed warmup count does not guarantee a stable optimization
state; inspect raw `samples` and increase `warmup` when early samples are
consistently slower. Set `warmup` to `0` to measure from the first invocation.

By default, an event loop turn occurs between sample invocations. An embedded
runner can disable this using `yieldBetweenSamples`. The runner executes
benchmarks serially, but it does not provide process isolation. Other work in
the process, JIT compilation, garbage collection, CPU frequency changes, and
system load can all affect results. Keep raw samples when comparing results and
investigate noisy or skewed distributions rather than treating a confidence
interval as a pass/fail threshold.

### Garbage collection

Warmup invocations can leave garbage on the heap that is collected during the
first measured samples, charging warmup allocations to measured work. The `gc`
option forces a full garbage collection outside the measured region:

* `'none'`: No garbage collection is forced. This is the default.
* `'once'`: A full garbage collection runs after warmup, before the first
  measured sample. Garbage produced by measured samples is still collected
  during measurement, so its cost remains part of the results.
* `'sample'`: A full garbage collection runs before every measured sample. This
  reduces variance between samples, but samples that are too short to trigger a
  collection on their own exclude the cost of collecting their garbage, which
  can make allocation-heavy code appear faster than it is in practice.

Forced collection runs after `beforeEach` hooks and any event loop turn between
samples, and is excluded from benchmark timeout accounting. The effective mode
is reported as `gc` in `'bench:plan'` events. The mode can be overridden for
every benchmark through `createRunner()`, [`run()`][], or [`--bench-gc`][].

Forcing garbage collection requires the `--expose-gc` flag, which also makes
`globalThis.gc()` available to benchmark code. A benchmark whose effective mode
is `'once'` or `'sample'` fails when the flag is not set. When `--bench-gc`
selects one of these modes, the command-line runner adds `--expose-gc` to
benchmark child processes automatically.

### Measurement integrity

A statistically consistent result does not prove that a benchmark measured the
intended work. An optimizing runtime can remove work whose result is unused or
specialize it more narrowly than the workload being modeled. Framework and loop
overhead can also dominate operations that are too short. To reduce these risks:

* Make values produced by measured work observable outside the measured
  interval, for example by validating an aggregate derived from every result
  or by passing each result to [`doNotOptimize()`][]. Passing them only through
  unused local computations is insufficient.
* Perform enough operations in each sample to amortize fixed timer reads and
  calls to `context.start()` and `context.end()`. If loop bookkeeping is material
  relative to one operation, batch multiple operations per iteration and report
  the total operation count.
* Inspect raw `samples` for trends that indicate insufficient warmup or
  optimization tiering, pauses consistent with garbage collection, and
  multimodal distributions.
* Validate surprising results with an independent benchmark shape that performs
  the same intended work differently.

`node:bench` does not force a particular optimization state or infer whether an
engine eliminated work. Such controls and diagnostics are runtime-specific and
heuristic, and do not replace validating the benchmark workload. The `spec`
reporter flags rates that are implausibly fast for real work, which often
indicates eliminated work, but the absence of that warning does not prove the
work was measured.

### Dynamic sampling and variable batches

Calling `context.done()` during a measured sample completes the benchmark after
that sample. This allows a higher-level tool to treat `samples` as a maximum and
implement a dynamic sampling policy.

The number of operations can differ between samples. Summary statistics treat
each sample's `rate` as one equally weighted observation. In particular,
`summary.mean` is the arithmetic mean of the per-sample rates. It is not the
pooled throughput calculated as:

```text
1_000_000_000 * sum(sample.operations) / sum(sample.duration_ns)
```

The two values can differ when sample durations vary because pooled throughput
weights each per-sample rate by its duration. A higher-level tool that varies
batch sizes should choose the aggregation that matches its analysis. It can
calculate pooled throughput from the raw `samples`; operation counts should be
summed as `bigint` values because their total can exceed
`Number.MAX_SAFE_INTEGER` even though each count cannot.

### Comparing benchmark results

`node:bench` does not designate a benchmark as a baseline or produce a pass/fail
comparison between runs. It exposes raw samples, stable benchmark identities,
parameters, and tags so that comparison policy can remain in higher-level
tools. A tool can use `benchId` to match the same declaration and parameters
across compatible source layouts, and use a tag or its own metadata to identify
a baseline.

Comparison tools should retain the raw sample rates and verify that execution
plans and relevant environment details are comparable. The appropriate analysis
depends on the experimental design and distribution. For example, independent
samples might use Welch's t-test or a rank-based test, while observations that
were deliberately paired require paired analysis. Tools should also consider
effect sizes, uncertainty, and correction when testing multiple benchmarks.
The general-purpose {Histogram} statistics in `node:perf_hooks` can support such
analysis, but the runner does not select a method or significance threshold.

---
Source: Node.js documentation, https://nodejs.org/api/bench.html. Licence: MIT.
