# ConcurrencySanitizer: Security considerations

ConcurrencySanitizer is a testing tool. Its runtime is not intended for
production executables and was not developed under security-sensitive runtime
constraints. Instrumented programs deliberately change scheduling and reserve
additional memory.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ConcurrencySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
