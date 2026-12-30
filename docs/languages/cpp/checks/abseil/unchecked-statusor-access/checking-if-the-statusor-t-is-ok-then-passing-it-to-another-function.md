# abseil-unchecked-statusor-access: Checking if the StatusOr<T> is ok, then passing it to another function

The check relies on local reasoning. The check and value access must
both happen in the same function. An access is considered unsafe even if
the caller of the function performing the access ensures that the status
of the `StatusOr<T>` is ok. For example:

```cpp
void g(absl::StatusOr<int> x) {
  use(*x); // unsafe: it is unclear whether the status of `x` is ok.
}

void f(absl::StatusOr<int> x) {
  if (x.ok()) {
    g(x);
  }
}
```

In such cases it is best to either pass the value directly when calling
a function or check that the status of the `StatusOr<T>` is ok in the
local scope of the callee. For example:

```cpp
void g(int val) {
  use(val);
}

void f(absl::StatusOr<int> x) {
  if (x.ok()) {
    g(*x);
  }
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.
