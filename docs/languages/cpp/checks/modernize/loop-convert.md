# modernize-loop-convert

This check converts `for(...; ...; ...)` loops to use the new range-based
loops in C++11.

Three kinds of loops can be converted:

- Loops over statically allocated arrays.
- Loops over containers, using iterators.
- Loops over array-like containers, using `operator[]` and `at()`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/loop-convert.html. Licence: Apache-2.0 with LLVM exceptions.
