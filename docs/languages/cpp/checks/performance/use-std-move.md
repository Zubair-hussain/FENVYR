# performance-use-std-move

Suggests insertion of `std::move(...)` to turn copy assignment operator calls
into move assignment ones, when deemed valid and profitable.

```cpp
void assign(std::vector<int>& out) {
  std::vector<int> some = make_vector();
  use_vector(some);
  out = some;
}

// becomes

void assign(std::vector<int>& out) {
  std::vector<int> some = make_vector();
  use_vector(some);
  out = std::move(some);
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/performance/use-std-move.html. Licence: Apache-2.0 with LLVM exceptions.
