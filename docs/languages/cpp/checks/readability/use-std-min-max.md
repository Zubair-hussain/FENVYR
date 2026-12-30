# readability-use-std-min-max

Replaces certain conditional statements with equivalent calls to
`std::min` or `std::max`.
Note: This may impact performance in critical code due to potential
additional stores compared to the original if statement.

Before:

```cpp
void foo() {
  int a = 2, b = 3;
  if (a < b)
    a = b;
}
```

After:

```cpp
void foo() {
  int a = 2, b = 3;
  a = std::max(a, b);
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/use-std-min-max.html. Licence: Apache-2.0 with LLVM exceptions.
