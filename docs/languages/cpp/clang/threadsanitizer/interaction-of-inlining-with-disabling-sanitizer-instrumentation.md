# ThreadSanitizer: Interaction of Inlining with Disabling Sanitizer Instrumentation

- A `no_sanitize` function will not be inlined heuristically by the compiler into a sanitized function.
- An `always_inline` function will adopt the instrumentation status of the function it is inlined into.
- Forcibly combining `no_sanitize` and `__attribute__((always_inline))` is not supported, and will often lead to unexpected results. To avoid mixing these attributes, use:

```c
// Note, __has_feature test for sanitizers is deprecated, and Clang will support __SANITIZE_<sanitizer>__ similar to GCC.
#if __has_feature(thread_sanitizer) || defined(__SANITIZE_THREAD__) || ... <other sanitizers>
#define ALWAYS_INLINE_IF_UNINSTRUMENTED
#else
#define ALWAYS_INLINE_IF_UNINSTRUMENTED __attribute__((always_inline))
#endif
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ThreadSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
