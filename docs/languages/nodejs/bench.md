# Benchmark runner

> Stability: 1.0 - Early Development

The `node:bench` module supports defining and running JavaScript benchmarks in
the current process, and running one benchmark file in a fresh child process.
The module is only available when Node.js is started with the
`--experimental-bench` flag and can only be imported with the `node:` scheme:

```mjs
import { bench, suite } from 'node:bench';
```

```cjs
const { bench, suite } = require('node:bench');
```

---
Source: Node.js documentation, https://nodejs.org/api/bench.html. Licence: MIT.
