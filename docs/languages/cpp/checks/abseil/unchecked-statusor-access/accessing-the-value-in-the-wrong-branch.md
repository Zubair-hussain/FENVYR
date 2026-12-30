# abseil-unchecked-statusor-access: Accessing the value in the wrong branch

The check is aware of the state of a `StatusOr<T>` object in different
branches of the code. For example:

```cpp
void f(absl::StatusOr<int> x) {
  if (x.ok()) {
  } else {
    use(*x); // unsafe: it is clear that the status of `x` is *not* ok.
  }
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.
