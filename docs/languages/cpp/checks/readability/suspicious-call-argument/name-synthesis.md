# readability-suspicious-call-argument: Name synthesis

When comparing the argument names and parameter names, the following logic is
used to gather the names for comparison:

Parameter names are the identifiers as written in the source code.

Argument names are:

- If a variable is passed, the variable's name.
- If a subsequent function call's return value is used as argument, the
  called function's name.
- Otherwise, empty string.

Empty argument or parameter names are ignored by the heuristics.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/suspicious-call-argument.html. Licence: Apache-2.0 with LLVM exceptions.
