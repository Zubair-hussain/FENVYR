# Introduction to Go 1.3: Performance

The performance of Go binaries for this release has improved in many cases due to changes
in the runtime and garbage collection, plus some changes to libraries.
Significant instances include:

  - The runtime handles defers more efficiently, reducing the memory footprint by about two kilobytes
    per goroutine that calls defer.
  - The garbage collector has been sped up, using a concurrent sweep algorithm,
    better parallelization, and larger pages.
    The cumulative effect can be a 50-70% reduction in collector pause time.
  - The race detector (see [this guide](/doc/articles/race_detector.html))
    is now about 40% faster.
  - The regular expression package [`regexp`](/pkg/regexp/)
    is now significantly faster for certain simple expressions due to the implementation of
    a second, one-pass execution engine.
    The choice of which engine to use is automatic;
    the details are hidden from the user.

Also, the runtime now includes in stack dumps how long a goroutine has been blocked,
which can be useful information when debugging deadlocks or performance issues.

---
Source: The Go project, https://go.dev/doc/go1.3. Licence: BSD 3-Clause, text CC BY 4.0.
