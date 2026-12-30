# MemorySanitizer: Report symbolization

MemorySanitizer uses an external symbolizer to print files and line numbers in
reports. Make sure that `llvm-symbolizer` binary is in `PATH`,
or set environment variable `MSAN_SYMBOLIZER_PATH` to point to it.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/MemorySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
