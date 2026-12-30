# fuchsia-overloaded-operator

Warns if an operator is overloaded, except for the assignment (copy and move)
operators.

For example:

```cpp
int operator+(int);     // Warning

B &operator=(const B &Other);  // No warning
B &operator=(B &&Other) // No warning
```

See the features disallowed in Fuchsia at <https://fuchsia.dev/fuchsia-src/development/languages/c-cpp/cxx>

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/fuchsia/overloaded-operator.html. Licence: Apache-2.0 with LLVM exceptions.
