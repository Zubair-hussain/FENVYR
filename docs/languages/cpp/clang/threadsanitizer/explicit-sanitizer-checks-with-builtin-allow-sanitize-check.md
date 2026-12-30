# ThreadSanitizer: Explicit Sanitizer Checks with __builtin_allow_sanitize_check

The `__builtin_allow_sanitize_check("thread")` builtin can be used to
conditionally execute code depending on whether ThreadSanitizer checks are
enabled and permitted by the current policy (after inlining). This is
particularly useful for inserting explicit, sanitizer-specific checks around
operations like syscalls or inline assembly, which might otherwise be unchecked
by the sanitizer.

Example:

```c
void __tsan_read8(void *);

inline __attribute__((always_inline))
void my_helper(void *addr) {
  if (__builtin_allow_sanitize_check("thread"))
    __tsan_read8(addr);
  // ... actual logic, e.g. inline assembly ...
  asm volatile ("..." : : "r" (addr) : "memory");
}

void instrumented_function() {
  ...
  my_helper(&shared_data); // checks are active
  ...
}

__attribute__((no_sanitize("thread")))
void uninstrumented_function() {
  ...
  my_helper(&shared_data); // checks are skipped
  ...
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ThreadSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
