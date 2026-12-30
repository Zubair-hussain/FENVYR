# abseil-unchecked-statusor-access: Lambdas

The check is capable of reporting unsafe `StatusOr<T>` accesses in
lambdas, but isn’t smart enough to propagate information from the
surrounding context through the lambda. This means that the following
pattern will be reported as an unsafe access:

```cpp
void f(absl::StatusOr<int> x) {
  if (x.ok()) {
    [&x]() {
      use(*x); // unsafe: it is unclear whether the status of `x` is ok.
    }
  }
}
```

To avoid the issue, you should instead capture the contained object,
either by value or by reference. An init-capture is useful for this,
here capturing by reference:

```cpp
void f(absl::StatusOr<int> x) {
  if (x.ok()) {
    [&x = *x]() {
      use(x);
    }
  }
}
```

Alternatively you could add a check inside the lambda where the value is
accessed:

```cpp
void f(absl::StatusOr<int> x) {
  [&x]() {
    if (x.ok()) {
      use(*x);
    }
  }
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.
