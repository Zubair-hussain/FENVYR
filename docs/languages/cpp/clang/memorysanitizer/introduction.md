# MemorySanitizer: Introduction

MemorySanitizer is a detector of uninitialized memory use. It consists of a
compiler instrumentation module and a run-time library.

Typical slowdown introduced by MemorySanitizer is **3x**.

Here is a non-exhaustive list of cases when MemorySanitizer will report an error:

- Uninitialized value was used in a conditional branch.
- Uninitialized pointer was used for memory accesses.
- Uninitialized value was passed to or returned from a function call, which is considered as an undefined behavior. The check can be disabled with `-fno-sanitize-memory-param-retval`.
- Uninitialized data was passed into some libc calls.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/MemorySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
