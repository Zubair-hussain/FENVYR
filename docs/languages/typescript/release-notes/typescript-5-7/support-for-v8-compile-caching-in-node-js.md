# Checks for Never-Initialized Variables: Support for V8 Compile Caching in Node.js

Node.js 22 supports [a new API called `module.enableCompileCache()`](https://github.com/nodejs/node/pull/54501).
This API allows the runtime to reuse some of the parsing and compilation work done after the first run of a tool.

TypeScript 5.7 now leverages the API so that it can start doing useful work sooner.
In some of our own testing, we've witnessed about a 2.5x speed-up in running `tsc --version`.

```
Benchmark 1: node ./built/local/_tsc.js --version (*without* caching)
  Time (mean ± σ):     122.2 ms ±   1.5 ms    [User: 101.7 ms, System: 13.0 ms]
  Range (min … max):   119.3 ms … 132.3 ms    200 runs

Benchmark 2: node ./built/local/tsc.js --version  (*with* caching)
  Time (mean ± σ):      48.4 ms ±   1.0 ms    [User: 34.0 ms, System: 11.1 ms]
  Range (min … max):    45.7 ms …  52.8 ms    200 runs

Summary
  node ./built/local/tsc.js --version ran
    2.52 ± 0.06 times faster than node ./built/local/_tsc.js --version
```

For more information, [see the pull request here](https://github.com/microsoft/TypeScript/pull/59720).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.7.html. Licence: CC BY 4.0, code MIT.
