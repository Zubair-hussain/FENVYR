# SanitizerCoverage: Inline 8bit-counters

**Experimental, may change or disappear in future**

With `-fsanitize-coverage=inline-8bit-counters` the compiler will insert
inline counter increments on every edge.
This is similar to `-fsanitize-coverage=trace-pc-guard` but instead of a
callback the instrumentation simply increments a counter.

Users need to implement a single function to capture the counters at startup.

```c++
extern "C"
void __sanitizer_cov_8bit_counters_init(char *start, char *end) {
  // [start,end) is the array of 8-bit counters created for the current DSO.
  // Capture this array in order to read/modify the counters.
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SanitizerCoverage.html. Licence: Apache-2.0 with LLVM exceptions.
