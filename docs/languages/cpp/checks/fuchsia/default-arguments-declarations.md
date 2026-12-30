# fuchsia-default-arguments-declarations

Warns if a function or method is declared with default parameters.

For example, the declaration:

```cpp
int foo(int value = 5) { return value; }
```

will cause a warning.

See the features disallowed in Fuchsia at <https://fuchsia.dev/fuchsia-src/development/languages/c-cpp/cxx>

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/fuchsia/default-arguments-declarations.html. Licence: Apache-2.0 with LLVM exceptions.
