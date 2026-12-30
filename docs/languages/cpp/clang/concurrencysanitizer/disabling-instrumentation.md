# ConcurrencySanitizer: Disabling instrumentation

Use `no_sanitize("concurrency")` to disable CSan memory-access instrumentation
for a function:

```c
__attribute__((no_sanitize("concurrency")))
void uninstrumented_function() {
  // ...
}
```

The `disable_sanitizer_instrumentation` attribute disables all sanitizer
instrumentation and takes precedence over `no_sanitize` attributes. Use either
form carefully: uninstrumented accesses cannot consume watchpoints and may
reduce detection or produce reports of unknown origin.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ConcurrencySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
