# readability-redundant-nested-if

Finds nested `if` statements that can be merged by combining their
conditions with `&&`.

Example:

```c++
if (a) {
  if (b) {
    work();
  }
}
```

becomes

```c++
if ((a) && (b)) {
  work();
}
```

The check also supports outer declaration conditions in C++17 and later:

```c++
if (bool X = ready()) {
  if (can_run()) {
    work();
  }
}
```

becomes

```c++
if (bool X = ready(); X && (can_run())) {
  work();
}
```

For `if constexpr`, dependent nested conditions are merged only when they can
be formed outside the discarded branch. This includes conditions such as
non-type template parameters and `requires` expressions, but excludes
conditions such as `sizeof(typename T::type)` after an earlier dependent
condition.

## Options

**`AllowUserDefinedBoolConversion`**

When `true`, the check also diagnoses chains whose merged conditions
require user-defined conversion to `bool`. Fix-its insert
`static_cast<bool>(...)` where needed so the merged condition still uses
built-in `&&` semantics. Default is `false`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/redundant-nested-if.html. Licence: Apache-2.0 with LLVM exceptions.
