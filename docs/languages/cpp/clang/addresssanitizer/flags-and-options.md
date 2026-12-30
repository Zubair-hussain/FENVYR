# AddressSanitizer: Flags and Options

Runtime flags can be passed to AddressSanitizer via the `ASAN_OPTIONS` environment
variable:

```console
$ ASAN_OPTIONS="verbosity=1:detect_stack_use_after_return=1" ./a.out
```

To see the full list of available flags, run an instrumented binary with
`ASAN_OPTIONS="help=1"`.

Flags passed via the `ASAN_OPTIONS` environment variable take precedence over
compile-time default options.

### Compile-time Default Options

Default options can be specified at compile/link time by defining
the `__asan_default_options` function in your source code:

```c++
#include <sanitizer/asan_interface.h>

extern "C" const char *__asan_default_options() {
  return "verbosity=1:detect_stack_use_after_return=1";
}
```

### Options Evaluation with Integrated Sanitizers

When running AddressSanitizer with integrated `LeakSanitizer` or `UndefinedBehaviorSanitizer`:

- `__asan_default_options()`, `__lsan_default_options()`, and `__ubsan_default_options()` are all evaluated independently by the runtime.
- The environment variables `ASAN_OPTIONS`, `LSAN_OPTIONS`, and `UBSAN_OPTIONS` are also parsed independently.

LSan and UBSan flags should be passed via their own environment variables (`LSAN_OPTIONS`, `UBSAN_OPTIONS`) or default option hooks (`__lsan_default_options()`, `__ubsan_default_options()`) rather than packed into `ASAN_OPTIONS` or `__asan_default_options()`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AddressSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
