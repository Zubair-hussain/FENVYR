# MemorySanitizer: Use-after-destruction detection

MemorySanitizer includes use-after-destruction detection. After invocation of
the destructor, the object will be considered no longer readable, and using
underlying memory will lead to error reports in runtime. Refer to the standard
for [lifetime](https://eel.is/c++draft/basic.life#1) definition.

This feature can be disabled with either:

1. Pass additional Clang option `-fno-sanitize-memory-use-after-dtor` during
   compilation.
2. Set environment variable `MSAN_OPTIONS=poison_in_dtor=0` before running
   the program.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/MemorySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
