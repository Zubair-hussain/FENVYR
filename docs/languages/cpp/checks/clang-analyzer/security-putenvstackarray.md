# clang-analyzer-security.PutenvStackArray

Finds calls to the function 'putenv' which pass a pointer to an automatic
(stack-allocated) array as the argument.

The clang-analyzer-security.PutenvStackArray check is an alias of
Clang Static Analyzer security.PutenvStackArray.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/clang-analyzer/security.PutenvStackArray.html. Licence: Apache-2.0 with LLVM exceptions.
