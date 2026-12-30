# AddressSanitizer: Introduction

AddressSanitizer is a fast memory error detector. It consists of a compiler
instrumentation module and a run-time library. The tool can detect the
following types of bugs:

- Out-of-bounds accesses to heap, stack and globals
- Use-after-free
- Use-after-return (clang flag `-fsanitize-address-use-after-return=(never|runtime|always)` default: `runtime`)
  :   - Enable with: `ASAN_OPTIONS=detect_stack_use_after_return=1` (already enabled on Linux).
      - Disable with: `ASAN_OPTIONS=detect_stack_use_after_return=0`.
- Use-after-scope (clang flag `-fsanitize-address-use-after-scope`)
- Double-free, invalid free
- Memory leaks (experimental)

Typical slowdown introduced by AddressSanitizer is **2x**.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AddressSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
