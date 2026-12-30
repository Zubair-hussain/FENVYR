# Benchmark runner: Command-line runner

The `--bench` flag runs one or more explicit benchmark files or glob patterns:

```console
node --experimental-bench --bench benchmark.mjs
node --experimental-bench --bench --bench-reporter=json 'benchmarks/**/*.js'
```

Files are sorted and executed serially. The default
`--bench-isolation=process` mode runs each file in a separate child process and
emits one aggregate summary. Structured events are transferred to the parent
without JSON conversion, preserving BigInt durations, errors, and parameter
values. Child writes to stdout and stderr are emitted as diagnostic records so
they do not corrupt reporter output.

`--bench-isolation=none` imports all files into the runner process. This mode
has lower startup overhead, but module, heap, and process state carry between
files, and user writes share stdout and stderr with reporters.

Worker-thread isolation is not a CLI mode. Each newly constructed {Worker} has a
separate V8 isolate, JavaScript heap, and event loop, typically with lower
startup cost than a child process. Reusing a worker preserves its module and heap
state. Workers also share libuv's process-wide thread pool and can share
process-global native or addon state, so they do not provide the same boundary
as process isolation.

Higher-level tools can experiment with worker isolation by loading benchmark
code inside a worker, measuring there, transferring structured sample data, and
passing it to [`context.record()`][]. The reported `duration_ns` can exclude
message transport when the worker captures both timestamps. Tools should
identify worker modules and workloads explicitly. They should not stringify
arbitrary functions or closures to move them between isolates, because closures
cannot be reconstructed with their original lexical environment.

Benchmark files passed to `--bench` should declare benchmarks but must not call
`run()`. The CLI supports `--bench-gc`, `--bench-name-pattern`,
`--bench-samples`, `--bench-warmup`, `--bench-reporter`, and
`--bench-reporter-destination`. See the [command-line options documentation][]
for details.

Preload modules passed through `--require` or `--import` should not declare
benchmarks. Such declarations are not associated with an entry file and have
an `entryFile` value of `null`. Their `fileRunId` identifies the runner or child
execution in which they occurred. With process isolation, a preload is evaluated
and its declarations run once for every benchmark child process.

---
Source: Node.js documentation, https://nodejs.org/api/bench.html. Licence: MIT.
