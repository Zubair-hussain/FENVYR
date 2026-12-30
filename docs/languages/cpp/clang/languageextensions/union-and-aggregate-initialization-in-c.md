# Clang Language Extensions: Union and aggregate initialization in C

In C23 (N2900), when an object is initialized from initializer `= {}`, all
elements of arrays, all members of structs, and the first members of unions are
empty-initialized recursively. In addition, all padding bits are initialized to
zero.

Clang guarantees the following behaviors:

- `1:` Clang supports initializer `= {}` mentioned above in all C
  standards.
- `2:` When unions are initialized from initializer `= {}`, bytes outside
  of the first members of unions are also initialized to zero.
- `3:` When unions, structures and arrays are initialized from initializer
  `= { initializer-list }`, all members not explicitly initialized in
  the initializer list are empty-initialized recursively. In addition, all
  padding bits are initialized to zero.

Currently, the above extension only applies to C source code, not C++.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
