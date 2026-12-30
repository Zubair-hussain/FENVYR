# LeakSanitizer: Suppressions

LeakSanitizer reports can be suppressed if you encounter leaks in third-party
libraries or known locations that cannot be fixed immediately.

### Suppression Format

Each suppression rule is specified on its own line in the form:

```text
leak:<pattern>
```

A memory leak is suppressed if `<pattern>` matches any function name, source
file name, or library/module name in the symbolized stack trace of the leak
report. Wildcards (`*`) are supported, and lines starting with `#` are treated
as comments.

Example suppression rules:

```text
# Suppress leak by function name (supports wildcards)
leak:MyKnownLeakyFunction
leak:*LeakyNamespace::*

# Suppress leak by source file name
leak:third_party/leaky_library.cpp

# Suppress leak by shared library / module name
leak:libcrypto.so
```

### Runtime Suppressions

To specify a suppressions file at runtime, pass its path via the `suppressions`
flag in the `LSAN_OPTIONS` environment variable:

```console
$ LSAN_OPTIONS="suppressions=MyLSan.supp" ./a.out
```

(When running LeakSanitizer as part of AddressSanitizer, `LSAN_OPTIONS` is still
used to pass LeakSanitizer-specific flags and suppressions.)

### Compile-time Default Suppressions

You can embed default suppressions directly into your executable at compile/link
time by defining the `__lsan_default_suppressions` function in your source code:

```c++
#include <sanitizer/lsan_interface.h>

extern "C" const char *__lsan_default_suppressions() {
  return "leak:MyKnownLeakyFunction\n"
         "leak:third_party/leaky_library.cpp\n"
         "leak:libcrypto.so\n";
}
```

Both default suppressions and suppressions passed in the file via
`LSAN_OPTIONS="suppressions=..."` will be parsed and applied.

### Programmatic Disabling

LeakSanitizer provides fine-grained programmatic control over leak detection
via `<sanitizer/lsan_interface.h>`:

- **Disable around specific code blocks**: Allocations made between calls to
  `__lsan_disable()` and `__lsan_enable()` will not be reported as leaks. This
  disabling is thread-local and only affects allocations made by the calling thread.
  In C++, you can use the RAII wrapper `__lsan::ScopedDisabler`:

  ```c++
  #include <sanitizer/lsan_interface.h>

  void foo() {
    __lsan::ScopedDisabler disabler;
    // Allocations made here will not be reported as leaks.
    leaky_third_party_init();
  }
  ```

- **Ignore specific objects**: `__lsan_ignore_object(const void *p)` marks the
  heap object pointed to by `p` (and anything reachable from it) as a non-leak.

- **Register custom root regions**: `__lsan_register_root_region(const void *p, size_t size)`
  and `__lsan_unregister_root_region(const void *p, size_t size)` register memory
  areas (such as custom memory pools or mapped regions) to be scanned for live
  pointers during leak checking.

- **Explicit leak checking**: `__lsan_do_leak_check()` triggers an immediate
  leak check. If leaks are detected and the `exitcode` flag is non-zero (default),
  the process terminates; otherwise, it returns normally. Calling this function
  disables subsequent automatic leak checks at process exit.
  `__lsan_do_recoverable_leak_check()` performs a leak check and returns `0` if
  no leaks were detected (or if leak detection is disabled), and `1` if leaks
  were found. It prints a report without terminating the process or disabling
  the end-of-process check.

- **Disable leak checking entirely**: Define `__lsan_is_turned_off()` to return
  `1` to disable leak checking for the program.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LeakSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
