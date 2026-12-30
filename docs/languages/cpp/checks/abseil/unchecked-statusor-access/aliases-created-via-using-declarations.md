# abseil-unchecked-statusor-access: Aliases created via using declarations

The check is aware of aliases of `StatusOr<T>` types that are created
via `using` declarations. For example:

```cpp
using StatusOrInt = absl::StatusOr<int>;

void f(StatusOrInt x) {
  use(*x); // unsafe: it is unclear whether the status of `x` is ok.
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.
