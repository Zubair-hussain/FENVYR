# ConcurrencySanitizer: Run-time flags

CSan reads options from the `CSAN_OPTIONS` environment variable:

```console
$ CSAN_OPTIONS="skip_watch=1000:udelay=200" ./a.out
```

The CSan-specific host options are:

- `skip_watch` (default: `4000`): Approximate number of accesses skipped by a
  thread before arming another watchpoint.
- `udelay` (default: `80`): Microseconds to delay after arming a watchpoint.
- `halt_on_error` (default: `false`): Terminate after the first host report.

These options currently control the host detector. The AMDGPU sampling rate and
delay interval are fixed. Common sanitizer options still control facilities
such as symbolization and report formatting on the host side of GPU reporting.

Use `CSAN_OPTIONS=help=1` to print all CSan and sanitizer-common options.
Programs may provide host defaults by defining:

```c++
extern "C" const char *__csan_default_options() {
  return "skip_watch=1000:udelay=200";
}
```

Environment options take precedence over `__csan_default_options`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ConcurrencySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
