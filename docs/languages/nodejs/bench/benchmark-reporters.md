# Benchmark runner: Benchmark reporters

The built-in reporters are available from the scheme-only
`node:bench/reporters` module:

```mjs
import { json, spec } from 'node:bench/reporters';
```

```cjs
const { json, spec } = require('node:bench/reporters');
```

Reporter values can be passed directly to `stream.compose()`:

```mjs
import { bench, run } from 'node:bench';
import { spec } from 'node:bench/reporters';
import process from 'node:process';

bench('example', (b) => {
  b.start();
  doWork();
  b.end(1);
});

run().compose(spec).pipe(process.stdout);
```

The built-in reporters collect a snapshot of the reporting process's
environment when they receive their first record. The snapshot contains:

* `node` {string} The value of `process.version`.
* `v8` {string} The value of `process.versions.v8`.
* `platform` {string} The value of `process.platform`.
* `arch` {string} The value of `process.arch`.
* `os` {Object} The operating system `type`, `release`, and `machine`, as
  returned by the corresponding [`os`][] functions.
* `cpus` {Object\[]} The logical CPUs grouped by `model`, with the `count` of
  each model.
* `availableParallelism` {number} The value of `os.availableParallelism()`.
* `memory` {Object} The `total` and `free` system memory in bytes, and the
  `constrained` memory limit in bytes, or `null` when the process is not
  constrained below the total system memory.
* `loadavg` {number\[]} The value of `os.loadavg()`.
* `execArgv` {string\[]} The value of `process.execArgv`.

With process isolation, reporters run in the parent process. Benchmark children
are started from the same executable, but their `execArgv` can differ.

The `spec` reporter buffers results and outputs a summary of the environment
followed by a concise table containing the sample count, mean rate, 95%
confidence interval for the mean, median rate, and warnings. A coefficient of
variation above 5% is reported as `noisy`, an absolute skewness above 1 is
reported as `skewed`, and a median rate of at least one operation per
nanosecond is reported as `implausible`, as it usually indicates that the
measured work was optimized away. The exact human-readable format is subject to
change.

The `json` reporter emits a `'bench:environment'` record containing the
environment snapshot before the first lifecycle record, and then emits every
lifecycle record as newline-delimited JSON.
BigInt values, including `duration_ns`, are encoded as decimal strings. Errors
are represented using their `name`, `message`, `stack`, `code`, `cause`, and
`errors` properties. As required by JSON, non-finite numbers are encoded as
`null`.

Custom reporters use the same composition contract. They can be transforms or
functions accepted by `stream.compose()`. The composed readable can be piped to
any writable destination:

```mjs
import { run } from 'node:bench';
import process from 'node:process';

async function* names(source) {
  for await (const { type, data } of source) {
    if (type === 'bench:complete') {
      yield `${data.name}\n`;
    }
  }
}

run().compose(names).pipe(process.stdout);
```

---
Source: Node.js documentation, https://nodejs.org/api/bench.html. Licence: MIT.
