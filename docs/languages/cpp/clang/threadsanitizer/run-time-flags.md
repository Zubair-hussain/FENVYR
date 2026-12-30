# ThreadSanitizer: Run-time Flags

ThreadSanitizer supports a number of run-time flags, which can be specified
in the `TSAN_OPTIONS` environment variable. Separate flags are separated
with spaces.

Example:

```console
$ TSAN_OPTIONS="history_size=7 halt_on_error=1" ./myprogram
```

The most common run-time flags are:

- `detect_deadlocks` (default: `true`): Controls whether deadlock detection is
  enabled.
- `exitcode` (default: `66`): Override the exit status if an error is found. Note
  that for ThreadSanitizer the default exitcode is 66, unlike other sanitizers.
- `force_seq_cst_atomics` (default: `false`): If set, all atomic operations are
  treated as sequentially consistent (seq_cst). Useful for debugging relaxed atomic
  ordering bugs.
- `halt_on_error` (default: `false`): Exit after the first reported error.
- `history_size` (default: `0`): Controls per-thread history size, which
  determines how many previous memory accesses are remembered per thread. If
  you see "failed to restore the stack" reports, try increasing this flag
  (values from 0 to 7 are supported).
- `ignore_interceptors_accesses` (default: `false` on Linux/Windows, `true`
  on Apple platforms): Ignore reads and writes from all interceptors.
- `ignore_noninstrumented_modules` (default: `false` on Linux/Windows, `true`
  on Apple platforms): Ignore interceptors called from non-instrumented modules.
- `log_path` (default: `""`): If set, write logs to `log_path.pid` instead of
  stderr. Special values are `stdout` and `stderr`.
- `print_full_thread_history` (default: `false`): Print creation stack traces for
  all threads involved in the report and their ancestor threads back to the main thread.
- `report_atomic_races` (default: `true`): Report races between atomic and
  plain memory accesses.
- `suppressions` (default: `""`): Path to a suppressions file.

To see the complete list of flags and their descriptions, run an instrumented
binary with the `help=1` option:

```console
$ TSAN_OPTIONS="help=1" ./myprogram
```

You can also refer to the source declarations in the LLVM repository under
`compiler-rt/lib/tsan/rtl/tsan_flags.inc` (ThreadSanitizer-specific flags)
and `compiler-rt/lib/sanitizer_common/sanitizer_flags.inc` (common sanitizer
flags).

Flags passed via the `TSAN_OPTIONS` environment variable take precedence over
compile-time default options.

Default options can also be specified at compile/link time by defining
`__tsan_default_options`:

```c++
#include <sanitizer/tsan_interface.h>

extern "C" const char *__tsan_default_options() {
  return "report_atomic_races=0:halt_on_error=1";
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ThreadSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
