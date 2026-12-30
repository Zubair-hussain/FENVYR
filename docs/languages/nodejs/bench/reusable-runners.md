# Benchmark runner: Reusable runners

The module-level declaration functions use a shared runner and schedule it
automatically. Higher-level tools can create isolated, explicitly started
runners instead:

```mjs
import { createRunner } from 'node:bench';

const runner = createRunner({ yieldBetweenSamples: false });

runner.bench('example', { samples: 100 }, (b) => {
  const operations = chooseOperationCount();
  b.start();
  runOperations(operations);
  const sample = b.end(operations);

  if (hasEnoughData(sample)) b.done();
});

for await (const record of runner.run()) {
  // Consume structured benchmark records.
}
```

Each runner has independent declarations, hooks, filtering, and output. Unlike
the module-level declarations, creating a benchmark on an explicit runner does
not schedule execution. This allows packages to collect declarations and start
them later. Calling the explicit runner's `run()` function prevents additional
declarations and a second call to `run()` is an error.

---
Source: Node.js documentation, https://nodejs.org/api/bench.html. Licence: MIT.
