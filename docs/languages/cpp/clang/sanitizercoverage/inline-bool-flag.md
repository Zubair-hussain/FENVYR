# SanitizerCoverage: Inline bool-flag

**Experimental, may change or disappear in future**

With `-fsanitize-coverage=inline-bool-flag` the compiler will insert
setting an inline boolean to true on every edge.
This is similar to `-fsanitize-coverage=inline-8bit-counter` but instead of
an increment of a counter, it just sets a boolean to true.

Users need to implement a single function to capture the flags at startup.

```c++
extern "C"
void __sanitizer_cov_bool_flag_init(bool *start, bool *end) {
  // [start,end) is the array of boolean flags created for the current DSO.
  // Capture this array in order to read/modify the flags.
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SanitizerCoverage.html. Licence: Apache-2.0 with LLVM exceptions.
