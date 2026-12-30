# MemorySanitizer: Usage

Simply compile and link your program with `-fsanitize=memory` flag.
The MemorySanitizer run-time library should be linked to the final
executable, so make sure to use `clang` (not `ld`) for the final
link step. When linking shared libraries, the MemorySanitizer run-time
is not linked, so `-Wl,-z,defs` may cause link errors (don't use it
with MemorySanitizer). To get a reasonable performance add `-O1` or
higher. To get meaningful stack traces in error messages add
`-fno-omit-frame-pointer`. To get perfect stack traces you may need
to disable inlining (just use `-O1`) and tail call elimination
(`-fno-optimize-sibling-calls`).

```console
% cat umr.cc
#include <stdio.h>

int main(int argc, char** argv) {
  int* a = new int[10];
  a[5] = 0;
  if (a[argc])
    printf("xx\n");
  return 0;
}

% clang -fsanitize=memory -fno-omit-frame-pointer -g -O2 umr.cc
```

If a bug is detected, the program will print an error message to
stderr and exit with a non-zero exit code.

```console
% ./a.out
WARNING: MemorySanitizer: use-of-uninitialized-value
    #0 0x7f45944b418a in main umr.cc:6
    #1 0x7f45938b676c in __libc_start_main libc-start.c:226
```

By default, MemorySanitizer exits on the first detected error. If you
find the error report hard to understand, try enabling
`origin tracking`.

### `__has_feature(memory_sanitizer)`

In some cases one may need to execute different code depending on
whether MemorySanitizer is enabled. `__has_feature` can be used for this purpose.

```c
#if defined(__has_feature)
#  if __has_feature(memory_sanitizer)
// code that builds only under MemorySanitizer
#  endif
#endif
```

### `__attribute__((no_sanitize("memory")))`

Some code should not be checked by MemorySanitizer. One may use the function
attribute `no_sanitize("memory")` to disable uninitialized checks in a
particular function. MemorySanitizer may still instrument such functions to
avoid false positives. This attribute may not be supported by other compilers,
so we suggest to use it together with `__has_feature(memory_sanitizer)`.

### `__attribute__((disable_sanitizer_instrumentation))`

The `disable_sanitizer_instrumentation` attribute can be applied to functions
to prevent all kinds of instrumentation. As a result, it may introduce false
positives and therefore should be used with care, and only if absolutely
required; for example for certain code that cannot tolerate any instrumentation
and resulting side-effects. This attribute overrides `no_sanitize("memory")`.

### Interaction of Inlining with Disabling Sanitizer Instrumentation

- A `no_sanitize` function will not be inlined heuristically by the compiler into a sanitized function.
- An `always_inline` function will adopt the instrumentation status of the function it is inlined into.
- Forcibly combining `no_sanitize` and `__attribute__((always_inline))` is not supported, and will often lead to unexpected results. To avoid mixing these attributes, use:

```c
// Note, __has_feature test for sanitizers is deprecated, and Clang will support __SANITIZE_<sanitizer>__ similar to GCC.
#if __has_feature(memory_sanitizer) || defined(__SANITIZE_MEMORY__) || ... <other sanitizers>
#define ALWAYS_INLINE_IF_UNINSTRUMENTED
#else
#define ALWAYS_INLINE_IF_UNINSTRUMENTED __attribute__((always_inline))
#endif
```

### Explicit Sanitizer Checks with `__builtin_allow_sanitize_check`

The `__builtin_allow_sanitize_check("memory")` builtin can be used to
conditionally execute code depending on whether MemorySanitizer checks are
enabled and permitted by the current policy (after inlining). This is
particularly useful for inserting explicit, sanitizer-specific checks around
operations like syscalls or inline assembly, which might otherwise be unchecked
by the sanitizer.

Example:

```c
void __msan_check_mem_is_initialized(const void *, size_t);

inline __attribute__((always_inline))
void my_send(void *addr, size_t size) {
  if (__builtin_allow_sanitize_check("memory"))
    __msan_check_mem_is_initialized(addr, size);
  // ... syscall or other logic where MSan may not see the access ...
  send(addr, size);
}

void instrumented_function() {
  ...
  my_send(buf, sizeof(buf)); // checks are active
  ...
}

__attribute__((no_sanitize("memory")))
void uninstrumented_function() {
  ...
  my_send(buf, sizeof(buf)); // checks are skipped
  ...
}
```

### Ignorelist

MemorySanitizer supports `src` and `fun` entity types in
`SanitizerSpecialCaseList`, that can be used to relax MemorySanitizer
checks for certain source files and functions. All "Use of uninitialized value"
warnings will be suppressed and all values loaded from memory will be
considered fully initialized.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/MemorySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
