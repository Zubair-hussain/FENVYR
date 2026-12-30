# readability-suspicious-call-argument

Finds function calls where the arguments passed are provided out of order,
based on the difference between the argument name and the parameter names
of the function.

Given a function call `f(foo, bar);` and a function signature
`void f(T tvar, U uvar)`, the arguments `foo` and `bar` are swapped if
`foo` (the argument name) is more similar to `uvar` (the other parameter)
than `tvar` (the parameter it is currently passed to) **and** `bar` is
more similar to `tvar` than `uvar`.

Warnings might indicate either that the arguments are swapped, or that the
names' cross-similarity might hinder code comprehension.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/suspicious-call-argument.html. Licence: Apache-2.0 with LLVM exceptions.
