# ThreadSanitizer: Ignorelist

ThreadSanitizer supports `src` and `fun` entity types in
`SanitizerSpecialCaseList`, that can be used to suppress data race reports
in the specified source files or functions. Unlike functions marked with
`no_sanitize("thread")` attribute, ignored functions are not instrumented
at all. This can lead to false positives due to missed synchronization via
atomic operations and missed stack frames in reports.

Example:

```bash
# Ignore exactly this function (the names are mangled in C++)
fun:_Z8MyFooBarv
# Ignore all functions containing MyFooBar
fun:*MyFooBar*
# Ignore the whole file
src:file_with_tricky_code.cc
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ThreadSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
