# cppcoreguidelines-avoid-do-while

Warns when using `do-while` loops. They are less readable than plain
`while` loops, since the termination condition is at the end and the
condition is not checked prior to the first iteration.
This can lead to subtle bugs.

This check implements [ES.75](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#res-do)
from the C++ Core Guidelines.

Examples:

```c++
int x;
do {
    std::cin >> x;
    // ...
} while (x < 0);
```

## Options

**`IgnoreMacros`**

Ignore the check when analyzing macros. This is useful for safely defining function-like macros:

```c++
#define FOO_BAR(x) \
do { \
  foo(x); \
  bar(x); \
} while(0)
```

Default is `false`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/cppcoreguidelines/avoid-do-while.html. Licence: Apache-2.0 with LLVM exceptions.
