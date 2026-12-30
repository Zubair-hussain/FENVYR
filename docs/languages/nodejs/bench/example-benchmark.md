# Benchmark runner: Example benchmark

Save the following as `benchmark.mjs`:

```mjs
import { bench, suite } from 'node:bench';

suite('URL', () => {
  const input = 'https://example.com/a?b=c';

  bench('construct', {
    samples: 30,
    params: { input: 'short' },
  }, (b) => {
    const operations = 10_000;
    let totalLength = 0;

    b.start();
    for (let i = 0; i < operations; i++) {
      totalLength += new URL(input).href.length;
    }
    b.end(operations);

    if (totalLength !== operations * input.length) {
      throw new Error('Unexpected URL result');
    }
  });
});
```

Run the benchmark from the command line:

```console
node --experimental-bench --bench benchmark.mjs
```

Benchmarks are executed serially in declaration order. Declared benchmarks are
scheduled automatically. Call `run()` during the same turn as the declarations
to consume the event stream or configure filtering.
If a benchmark run started automatically or through the module-level `run()`
fails, the process exit code is set to `1` unless `process.exitCode` has
already been set. Runners created with [`createRunner()`][] leave the exit code
to their caller.

---
Source: Node.js documentation, https://nodejs.org/api/bench.html. Licence: MIT.
