# abseil-unchecked-statusor-access: Ensuring that the status is ok using common macros

The check is aware of common macros like `ABSL_CHECK` or `ABSL_CHECK_OK`.
Those can be used to ensure that the status of a `StatusOr<T>` object
is ok. For example:

```cpp
void f(absl::StatusOr<int> x) {
  ABSL_CHECK_OK(x);
  use(*x);
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.
