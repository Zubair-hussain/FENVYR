# LeakSanitizer: Flags and Options

Runtime flags can be passed to LeakSanitizer via the `LSAN_OPTIONS` environment
variable:

```console
$ LSAN_OPTIONS="print_suppressions=0:report_objects=1" ./a.out
```

To see the full list of available flags, run an instrumented binary with
`LSAN_OPTIONS="help=1"`.

Flags passed via the `LSAN_OPTIONS` environment variable take precedence over
compile-time default options.

### Compile-time Default Options

Default options can also be specified at compile/link time by defining
`__lsan_default_options`:

```c++
#include <sanitizer/lsan_interface.h>

extern "C" const char *__lsan_default_options() {
  return "print_suppressions=0:report_objects=1";
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LeakSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
