# C++ Safe Buffers: Introduction

Clang can be used to harden your C++ code against buffer overflows, an otherwise
common security issue with C-based languages.

The solution described in this document is an integrated programming model as
it combines:

- a family of opt-in Clang warnings (`-Wunsafe-buffer-usage`) emitted at
  during compilation to help you update your code to encapsulate and propagate
  the bounds information associated with pointers;
- runtime assertions implemented as part of
  ([libc++ hardening modes](https://libcxx.llvm.org/Hardening.html))
  that eliminate undefined behavior as long as the coding convention
  is followed and the bounds information is therefore available and correct.

The goal of this work is to enable development of bounds-safe C++ code. It is
not a "push-button" solution; depending on your codebase's existing
coding style, significant (even if largely mechanical) changes to your code
may be necessary. However, it allows you to achieve valuable safety guarantees
on security-critical parts of your codebase.

This solution is under active development. It is already useful for its purpose
but more work is being done to improve ergonomics and safety guarantees
and reduce adoption costs.

The solution aligns in spirit with the "Ranges" safety profile
that was [proposed](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2024/p3274r0.pdf)
by Bjarne Stroustrup for standardization alongside other C++ safety features.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SafeBuffers.html. Licence: Apache-2.0 with LLVM exceptions.
