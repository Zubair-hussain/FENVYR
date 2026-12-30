# performance-trivially-destructible

Finds types that could be made trivially-destructible by removing out-of-line
defaulted destructor declarations.

```cpp
struct A: TrivialType {
  ~A(); // Makes A non-trivially-destructible.
  TrivialType trivial_fields;
};
A::~A() = default;
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/performance/trivially-destructible.html. Licence: Apache-2.0 with LLVM exceptions.
