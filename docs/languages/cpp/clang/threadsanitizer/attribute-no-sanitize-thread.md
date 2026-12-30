# ThreadSanitizer: __attribute__((no_sanitize("thread")))

Some code should not be instrumented by ThreadSanitizer. One may use the
function attribute `no_sanitize("thread")` to disable instrumentation of plain
(non-atomic) loads/stores in a particular function. ThreadSanitizer still
instruments such functions to avoid false positives and provide meaningful stack
traces. This attribute may not be supported by other compilers, so we suggest
to use it together with `__has_feature(thread_sanitizer)`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ThreadSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
