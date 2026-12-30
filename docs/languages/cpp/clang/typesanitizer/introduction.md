# TypeSanitizer: Introduction

The TypeSanitizer is a detector for strict type aliasing violations. It consists of a compiler
instrumentation module and a run-time library. C/C++ has type-based aliasing rules, and LLVM
can exploit these for optimizations given the TBAA metadata Clang emits. In general, a pointer
of a given type cannot access an object of a different type, with only a few exceptions.

These rules aren't always apparent to users, which leads to code that violates these rules
(e.g. for type punning). This can lead to optimization passes introducing bugs unless the
code is build with `-fno-strict-aliasing`, sacrificing performance.

TypeSanitizer is built to catch when these strict aliasing rules have been violated, helping
users find where such bugs originate in their code despite the code looking valid at first glance.

Typical memory overhead introduced by TypeSanitizer is about **8x**. Runtime slowdown varies greatly
depending on how often the instrumented code relies on type aliasing. In the best case slowdown is
**2x-3x**.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/TypeSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
