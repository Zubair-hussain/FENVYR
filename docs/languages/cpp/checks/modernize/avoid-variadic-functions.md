# modernize-avoid-variadic-functions

Find all function definitions (but not declarations) of C-style variadic
functions.

Instead of C-style variadic functions, C++ function parameter pack should be
used.

## References

This check corresponds to the CERT C++ Coding Standard rule
[DCL50-CPP. Do not define a C-style variadic function](https://cmu-sei.github.io/secure-coding-standards/sei-cert-cpp-coding-standard/rules/declarations-and-initialization-dcl/dcl50-cpp/).

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/avoid-variadic-functions.html. Licence: Apache-2.0 with LLVM exceptions.
