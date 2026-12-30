# cppcoreguidelines-pro-bounds-pointer-arithmetic

This check flags all usage of pointer arithmetic, because it could lead to an
invalid pointer. Subtraction of two pointers is not flagged by this check.

Pointers should only refer to single objects, and pointer arithmetic is fragile
and easy to get wrong. `span<T>` is a bounds-checked, safe type for accessing
arrays of data.

This rule is part of the [Bounds safety (Bounds 1)](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#pro-bounds-arithmetic)
profile from the C++ Core Guidelines.

## Options

**`AllowIncrementDecrementOperators`**

When enabled, the check will allow using the prefix/postfix increment or
decrement operators on pointers. Default is `false`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/cppcoreguidelines/pro-bounds-pointer-arithmetic.html. Licence: Apache-2.0 with LLVM exceptions.
