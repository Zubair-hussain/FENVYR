# SanitizerCoverage: Disabling instrumentation with __attribute__((no_sanitize("coverage")))

It is possible to disable coverage instrumentation for select functions via the
function attribute `__attribute__((no_sanitize("coverage")))`. Because this
attribute may not be supported by other compilers, it is recommended to use it
together with `__has_feature(coverage_sanitizer)`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SanitizerCoverage.html. Licence: Apache-2.0 with LLVM exceptions.
