# llvmlibc-inline-function-decl

Checks that all implicitly and explicitly inline functions in header files are
tagged with the `LIBC_INLINE` macro, except for functions implicit to classes
or deleted functions.
See the [libc style guide](https://libc.llvm.org/dev/code_style.html) for more
information about this macro.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/llvmlibc/inline-function-decl.html. Licence: Apache-2.0 with LLVM exceptions.
